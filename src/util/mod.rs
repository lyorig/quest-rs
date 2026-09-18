use sandlot::{Result, renderer::Renderer, resource::Ref, surface::Surface, texture::Texture};

pub mod resource_loader;
pub mod scheduler;

/// In debug builds, calls [`Result::expect`] on the passed value.
/// Otherwise, the value is ignored.
///
/// This can be used as a debug-only [`Result::expect`].
///
/// # Example
/// ```rust
/// use sandlot::chk;
/// use sandlot::traits::Ref;
/// use sandlot::renderer::Renderer;
///
/// fn render(rnd: Ref<Renderer>) {
///     // this should never really fail, but just in case
///     chk!(rnd.clear());
/// }
/// ```
#[macro_export]
macro_rules! chk {
    ($res:expr) => {
        cfg_select! {
            debug_assertions => {
                $res.expect("An SDL call failed unexpectedly")
            },
            _ => {
                _ = $res
            }
        }
    };
}

/// Reads a [`Texture`]'s pixels using a [`Renderer`] into a [`Surface`].
pub fn read_pixels<'ctx, 'vid, 'wnd>(
    rnd: Ref<Renderer<'ctx, 'vid, 'wnd>>,
    tex: Ref<Texture<'ctx, 'vid, 'wnd, '_>>,
) -> Result<Surface> {
    let old_tgt = unsafe { rnd.xchg_target(tex) }?;
    let surface = rnd.read_target(None)?;

    rnd.set_target_opt(old_tgt)?;

    Ok(surface)
}
