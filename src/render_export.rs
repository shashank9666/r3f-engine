use super::*;

impl Renderer {
    /// Draw scene-only pixels into a private framebuffer, leaving viewport history untouched.
    pub(crate) unsafe fn render_rgba(
        &self,
        gl: &glow::Context,
        view: &View,
        size: [u32; 2],
        restore: Option<glow::Framebuffer>,
    ) -> Result<Vec<u8>, String> {
        let [width, height] = size;
        let max = gl.get_parameter_i32(glow::MAX_RENDERBUFFER_SIZE) as u32;
        if width == 0 || height == 0 || width > max.min(3840) || height > max.min(2160) {
            return Err("Unsupported render resolution.".into());
        }
        let w = width as i32;
        let h = height as i32;
        let fbo = gl.create_framebuffer()?;
        let mut buffers = [None, None];
        let output = (|| {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            for (i, (format, attachment)) in [
                (glow::RGBA8, glow::COLOR_ATTACHMENT0),
                (glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT),
            ]
            .into_iter()
            .enumerate()
            {
                let buffer = gl.create_renderbuffer()?;
                buffers[i] = Some(buffer);
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(buffer));
                gl.renderbuffer_storage(glow::RENDERBUFFER, format, w, h);
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    attachment,
                    glow::RENDERBUFFER,
                    Some(buffer),
                );
            }
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                return Err("Couldn't allocate the OpenGL export framebuffer.".into());
            }
            let mut effects = motion_blur::MotionBlur::default();
            self.paint_impl(gl, view, [0, 0, w, h], Some(fbo), Some(&mut effects));
            effects.destroy_target(gl);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            let mut rgba = vec![0u8; width as usize * height as usize * 4];
            gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut rgba)),
            );
            let row = width as usize * 4;
            for y in 0..height as usize / 2 {
                let (head, tail) = rgba.split_at_mut((height as usize - 1 - y) * row);
                head[y * row..(y + 1) * row].swap_with_slice(&mut tail[..row]);
            }
            Ok(rgba)
        })();
        gl.bind_framebuffer(glow::FRAMEBUFFER, restore);
        for buffer in buffers.into_iter().flatten() {
            gl.delete_renderbuffer(buffer);
        }
        gl.delete_framebuffer(fbo);
        output
    }
}
