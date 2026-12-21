//! Clipboard images in types other than PNG, on Linux.
//!
//! arboard reads only `image/png` there. Most programs offer PNG, but some copy a
//! photo or a web image only as JPEG, WebP, GIF or BMP, so when there is no PNG
//! Xuan asks for those itself: through the data-control protocol on Wayland, as
//! arboard does, and through the X selection otherwise.

use std::io::Read;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use x11rb::connection::Connection as _;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt as _, CreateWindowAux, EventMask, Property, WindowClass,
};

/// The types read when there is no PNG, most preferred first: lossless before lossy.
pub(super) const IMAGE_TYPES: [&str; 4] = ["image/webp", "image/bmp", "image/jpeg", "image/gif"];
/// More than any image Xuan could open; a larger one is refused rather than read on.
const MAX_BYTES: usize = 512 * 1024 * 1024;
/// How long the owner of the X selection may take to answer each request.
const X11_TIMEOUT: Duration = Duration::from_secs(5);

/// The most preferred image type among those offered.
pub(super) fn image_type<'a>(
    offered: impl IntoIterator<Item = &'a str> + Clone,
) -> Option<&'static str> {
    IMAGE_TYPES
        .into_iter()
        .find(|mime| offered.clone().into_iter().any(|offer| offer == *mime))
}

/// The clipboard's image in one of [`IMAGE_TYPES`], with its type: from Wayland when
/// Xuan runs there and the compositor offers data control, else from X11.
pub(super) fn image() -> Result<Option<(&'static str, Vec<u8>)>> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        match wayland_image() {
            Ok(image) => return Ok(image),
            // Without data control (GNOME), XWayland's selection still mirrors the clipboard.
            Err(_) if std::env::var_os("DISPLAY").is_some() => {}
            Err(error) => return Err(error),
        }
    }
    if std::env::var_os("DISPLAY").is_some() {
        return x11_image();
    }
    Ok(None)
}

pub(super) fn wayland_image() -> Result<Option<(&'static str, Vec<u8>)>> {
    use wl_clipboard_rs::paste::{
        ClipboardType, Error, MimeType, Seat, get_contents, get_mime_types,
    };
    let offered = match get_mime_types(ClipboardType::Regular, Seat::Unspecified) {
        Ok(offered) => offered,
        Err(Error::ClipboardEmpty | Error::NoSeats) => return Ok(None),
        Err(error) => return Err(error).context("Could not read the Wayland clipboard"),
    };
    let Some(mime) = image_type(offered.iter().map(String::as_str)) else {
        return Ok(None);
    };
    let (pipe, _) = match get_contents(
        ClipboardType::Regular,
        Seat::Unspecified,
        MimeType::Specific(mime),
    ) {
        Ok(contents) => contents,
        // The clipboard changed between the two requests.
        Err(Error::ClipboardEmpty | Error::NoMimeType) => return Ok(None),
        Err(error) => return Err(error).context("Could not read the Wayland clipboard"),
    };
    let mut bytes = Vec::new();
    pipe.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        bail!("The clipboard image is too large");
    }
    Ok((!bytes.is_empty()).then_some((mime, bytes)))
}

pub(super) fn x11_image() -> Result<Option<(&'static str, Vec<u8>)>> {
    let (connection, screen) = x11rb::connect(None).context("Could not connect to X11")?;
    let root = connection.setup().roots[screen].root;
    let window = connection.generate_id()?;
    connection.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT,
        window,
        root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        x11rb::COPY_FROM_PARENT,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )?;
    let atom = |name: &str| -> Result<u32> {
        Ok(connection
            .intern_atom(false, name.as_bytes())?
            .reply()?
            .atom)
    };
    let request = X11Request {
        connection: &connection,
        window,
        selection: atom("CLIPBOARD")?,
        property: atom("XUAN_CLIPBOARD")?,
        incr: atom("INCR")?,
    };
    let result = (|| {
        let Some(targets) = request.read(atom("TARGETS")?)? else {
            return Ok(None);
        };
        let targets: Vec<u32> = targets
            .as_chunks::<4>()
            .0
            .iter()
            .map(|atom| u32::from_ne_bytes(*atom))
            .collect();
        let mut offered = Vec::new();
        for mime in IMAGE_TYPES {
            if targets.contains(&atom(mime)?) {
                offered.push(mime);
            }
        }
        let Some(mime) = image_type(offered.iter().copied()) else {
            return Ok(None);
        };
        Ok(request
            .read(atom(mime)?)?
            .filter(|bytes| !bytes.is_empty())
            .map(|bytes| (mime, bytes)))
    })();
    let _ = connection.destroy_window(window);
    let _ = connection.flush();
    result
}

struct X11Request<'a, C: x11rb::connection::Connection> {
    connection: &'a C,
    window: u32,
    selection: u32,
    property: u32,
    incr: u32,
}

impl<C: x11rb::connection::Connection> X11Request<'_, C> {
    /// The selection converted to `target`, read in pieces when the owner sends it
    /// incrementally (as large images are); `None` when the owner refuses.
    fn read(&self, target: u32) -> Result<Option<Vec<u8>>> {
        let connection = self.connection;
        connection.convert_selection(
            self.window,
            self.selection,
            target,
            self.property,
            x11rb::CURRENT_TIME,
        )?;
        connection.flush()?;
        let converted = self.wait(|event| match event {
            Event::SelectionNotify(notify) if notify.requestor == self.window => {
                Some(notify.property != u32::from(AtomEnum::NONE))
            }
            _ => None,
        })?;
        if !converted {
            return Ok(None);
        }
        let reply = self.take_property()?;
        if reply.type_ != self.incr {
            return Ok(Some(reply.value));
        }
        // Deleting the INCR property (done by `take_property`) asks for the first piece;
        // each piece arrives as a new value, and an empty one ends the transfer.
        let mut bytes = Vec::new();
        loop {
            self.wait(|event| match event {
                Event::PropertyNotify(notify)
                    if notify.window == self.window
                        && notify.atom == self.property
                        && notify.state == Property::NEW_VALUE =>
                {
                    Some(())
                }
                _ => None,
            })?;
            let piece = self.take_property()?.value;
            if piece.is_empty() {
                return Ok(Some(bytes));
            }
            if bytes.len() + piece.len() > MAX_BYTES {
                bail!("The clipboard image is too large");
            }
            bytes.extend(piece);
        }
    }

    fn take_property(&self) -> Result<x11rb::protocol::xproto::GetPropertyReply> {
        let reply = self
            .connection
            .get_property(
                true,
                self.window,
                self.property,
                AtomEnum::ANY,
                0,
                (MAX_BYTES / 4) as u32 + 1,
            )?
            .reply()?;
        if reply.value.len() > MAX_BYTES {
            bail!("The clipboard image is too large");
        }
        Ok(reply)
    }

    /// Waits for the first event `matches` accepts, or fails after [`X11_TIMEOUT`].
    fn wait<T>(&self, matches: impl Fn(&Event) -> Option<T>) -> Result<T> {
        let deadline = Instant::now() + X11_TIMEOUT;
        loop {
            while let Some(event) = self.connection.poll_for_event()? {
                if let Some(found) = matches(&event) {
                    return Ok(found);
                }
            }
            if Instant::now() >= deadline {
                bail!("The program that owns the clipboard did not answer");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, RgbaImage};
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    fn lossless_types_are_preferred_and_others_ignored() {
        assert_eq!(image_type(["image/jpeg", "image/webp"]), Some("image/webp"));
        assert_eq!(
            image_type(["text/plain", "image/gif", "image/jpeg"]),
            Some("image/jpeg")
        );
        assert_eq!(image_type(["text/plain", "image/x-icon"]), None);
    }

    /// Noise, so the encoded image is large enough for X11 to send it in pieces.
    fn encoded(width: u32, height: u32, format: ImageFormat) -> (RgbaImage, Vec<u8>) {
        let mut seed = 0x2545_f491_u32;
        let pixels = RgbaImage::from_fn(width, height, |_, _| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let [r, g, b, _] = seed.to_le_bytes();
            image::Rgba([r, g, b, 255])
        });
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(pixels.clone())
            .to_rgb8()
            .write_to(&mut std::io::Cursor::new(&mut bytes), format)
            .unwrap();
        (pixels, bytes)
    }

    /// Puts `bytes` on the clipboard as `mime` with a command that keeps serving it.
    fn copy(command: &mut Command, bytes: &[u8]) {
        // The server outlives the test; it must not hold the test's output open.
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        // Both tools fork a server and exit once it holds the clipboard.
        assert!(child.wait().unwrap().success());
        std::thread::sleep(Duration::from_millis(300));
    }

    #[test]
    #[ignore = "needs an isolated Wayland and XWayland display: set XUAN_ISOLATED_CLIPBOARD=1"]
    fn jpeg_and_webp_are_read_from_wayland_and_x11() {
        assert!(
            std::env::var_os("XUAN_ISOLATED_CLIPBOARD").is_some(),
            "this test replaces the clipboard; run it on a display of its own, such as \
             kwin_wayland --virtual --xwayland"
        );

        // Wayland: a JPEG only, as `wl-copy < photo.jpg` offers it.
        let (_, jpeg) = encoded(40, 30, ImageFormat::Jpeg);
        copy(
            Command::new("wl-copy").args(["--type", "image/jpeg"]),
            &jpeg,
        );
        assert_eq!(wayland_image().unwrap(), Some(("image/jpeg", jpeg.clone())));
        // The whole paste: arboard finds no PNG and the fallback decodes the JPEG.
        let mut clipboard = arboard::Clipboard::new().unwrap();
        let Ok(super::super::ClipboardContent::Image(pixels)) =
            super::super::read_clipboard(Some(&mut clipboard), None)
        else {
            panic!("a JPEG on the clipboard must paste as an image")
        };
        assert_eq!(pixels.dimensions(), (40, 30));

        // X11: a WebP large enough to arrive incrementally.
        let (pixels, webp) = encoded(600, 500, ImageFormat::WebP);
        assert!(webp.len() > 512 * 1024, "{} bytes", webp.len());
        copy(
            Command::new("xclip").args(["-selection", "clipboard", "-target", "image/webp", "-in"]),
            &webp,
        );
        assert_eq!(x11_image().unwrap(), Some(("image/webp", webp)));
        let Ok(super::super::ClipboardContent::Image(pasted)) =
            super::super::read_clipboard(Some(&mut clipboard), None)
        else {
            panic!("a WebP on the clipboard must paste as an image")
        };
        // Lossless WebP keeps every pixel.
        assert_eq!(pasted, pixels);

        // Text is not an image, on either side.
        copy(&mut Command::new("wl-copy"), b"notes");
        assert_eq!(wayland_image().unwrap(), None);
        copy(
            Command::new("xclip").args(["-selection", "clipboard", "-in"]),
            b"notes",
        );
        assert_eq!(x11_image().unwrap(), None);
    }
}
