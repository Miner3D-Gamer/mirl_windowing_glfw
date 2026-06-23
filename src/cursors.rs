// //use crate::misc::copyable_list::buffer_to_copy_list;

#[cfg(feature = "cursor_show_hotspot")]
use mirl_buffer::traits::BufferSetPixel;
use mirl_input::mouse::{
    DefaultCursorColorInfo, LoadCursorError, LoadDefaultCustomCursor,
    cursors::{CursorResolution, DefaultCursors, RawCursor},
    loading::get_raw_default_cursors,
};
use mirl_system::cursors::{CursorType, UseCursorError};
/// Create a Cursor type for glfw
///
/// # Errors
/// [`LoadCursorError`]
pub fn cursor_from_raw_cursor(raw_cursor: RawCursor) -> Result<GlfwRawCursor, LoadCursorError> {
    #[cfg(feature = "cursor_show_hotspot")]
    let mut raw_cursor = raw_cursor;

    #[cfg(feature = "cursor_show_hotspot")]
    raw_cursor.image.set_pixel_safe(
        (raw_cursor.hotspot.0 as usize, raw_cursor.hotspot.1 as usize),
        mirl_graphics::colors::RED,
    );
    GlfwRawCursor::new(raw_cursor)
}

/// A cursor instance for GLFW
pub struct GlfwRawCursor {
    /// The internal cursor
    pub cursor: glfw::Cursor,
    /// Why are we storing a copy? Because there is no way to retrieve any data from [`glfw::Cursor`] after its creation
    pub original: RawCursor,
}
impl PartialEq<Self> for GlfwRawCursor {
    fn eq(&self, other: &Self) -> bool {
        self.original == other.original
    }
}
impl Clone for GlfwRawCursor {
    fn clone(&self) -> Self {
        // Safety: This previous one was fine so this one is too.
        unsafe { Self::new(self.original.clone()).unwrap_unchecked() }
    }
}
impl std::fmt::Debug for GlfwRawCursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlfwRawCursor")
            .field("cursor", &self.original)
            .finish()
    }
}
use mirl_extensions::TryIntoPatch;
impl CursorType<&mut glfw::Window> for GlfwRawCursor {
    fn new(cursor: RawCursor) -> Result<Self, LoadCursorError> {
        let original = cursor.clone();
        // let given = new_cursor;
        // let buffer = &given.0;
        let pixel: glfw::PixelImage = cursor
            .image
            .try_into_value()
            .ok_or_else(|| LoadCursorError::InvalidImageData("Image too big".to_string()))?;
        //println!("Cursor dimensions: {} x {}", given.1, given.2);

        let new = glfw::Cursor::create_from_pixels(
            pixel,
            u32::from(cursor.hotspot.0),
            u32::from(cursor.hotspot.1),
        );

        Ok(Self {
            cursor: new,
            original,
        })
    }
    fn use_cursor(&self, input: &mut glfw::Window) -> Result<(), UseCursorError> {
        // TODO: If we have to clone the struct anyways, we only need to store the original and just create the glfw version upon request
        input.set_cursor(Some(self.clone().cursor));
        Ok(())
    }
}

// /// Load a cursor SVG and replace it's placeholders with actual Colors
// ///
// /// # Errors
// /// When rasterization fails
// #[allow(clippy::needless_pass_by_value)]
// pub fn load_base_cursor_with_file(
//     cursor: BaseCursor,
//     size: CursorResolution,
//     svg_data: String,
// ) -> core::result::Result<Cursor, LoadCursorError> {
//     // // Adjust hotspot because of the psycho who made the cursor not a multiple of 16
//     // let adjusted_hotspot_x = ((f64::from(cursor.hot_spot_x) / EXPECTED_SIZE)
//     //     * f64::from(wanted_size))
//     // .round() as u32;
//     // let adjusted_hotspot_y = ((f64::from(cursor.hot_spot_y) / EXPECTED_SIZE)
//     //     * f64::from(wanted_size))
//     // .round() as u32;

//     Ok(cursor_from_buffer(
//         buffer,
//         (u32::from(cursor.hot_spot_x), u32::from(cursor.hot_spot_y)),
//     ))
// }

impl LoadDefaultCustomCursor for GlfwRawCursor {
    fn get_default_custom_cursors(
        size: CursorResolution,
        color_info: DefaultCursorColorInfo,
    ) -> Result<DefaultCursors<Self>, LoadCursorError> {
        get_glfw_default_cursors(size, color_info)
    }
}

/// Get the default cursors in image + hotspot form ([`DefaultRawSVGCursor`])
///
/// # Errors
/// [`LoadCursorError`]
pub fn get_glfw_default_cursors(
    size: CursorResolution,
    color_info: DefaultCursorColorInfo,
) -> Result<DefaultCursors<GlfwRawCursor>, LoadCursorError> {
    let raw_cursors = get_raw_default_cursors(size, color_info);

    #[rustfmt::skip]
    let final_cursors = DefaultCursors {
        alias:                  cursor_from_raw_cursor(raw_cursors.alias)?,
        resize_all:             cursor_from_raw_cursor(raw_cursors.resize_all)?,
        arrow_bottom_left:      cursor_from_raw_cursor(raw_cursors.arrow_bottom_left)?,
        arrow_bottom_right:     cursor_from_raw_cursor(raw_cursors.arrow_bottom_right)?,
        arrow_bottom_stop:      cursor_from_raw_cursor(raw_cursors.arrow_bottom_stop)?,
        cell:                   cursor_from_raw_cursor(raw_cursors.cell)?,
        centered_pointer:       cursor_from_raw_cursor(raw_cursors.centered_pointer)?,
        color_picker:           cursor_from_raw_cursor(raw_cursors.color_picker)?,
        context_menu:           cursor_from_raw_cursor(raw_cursors.context_menu)?,
        copy:                   cursor_from_raw_cursor(raw_cursors.copy)?,
        crosshair:              cursor_from_raw_cursor(raw_cursors.crosshair)?,
        pointer:                cursor_from_raw_cursor(raw_cursors.pointer)?,
        closed_hand:            cursor_from_raw_cursor(raw_cursors.closed_hand)?,
        closed_hand_no_drop:    cursor_from_raw_cursor(raw_cursors.closed_hand_no_drop)?,
        arrow_down:             cursor_from_raw_cursor(raw_cursors.arrow_down)?,
        draft:                  cursor_from_raw_cursor(raw_cursors.draft)?,
        fleur:                  cursor_from_raw_cursor(raw_cursors.fleur)?,
        help:                   cursor_from_raw_cursor(raw_cursors.help)?,
        arrow_left:             cursor_from_raw_cursor(raw_cursors.arrow_left)?,
        arrow_left_stop:        cursor_from_raw_cursor(raw_cursors.arrow_left_stop)?,
        no_drop:                cursor_from_raw_cursor(raw_cursors.no_drop)?,
        not_allowed:            cursor_from_raw_cursor(raw_cursors.not_allowed)?,
        open_hand:              cursor_from_raw_cursor(raw_cursors.open_hand)?,
        pencil:                 cursor_from_raw_cursor(raw_cursors.pencil)?,
        pirate:                 cursor_from_raw_cursor(raw_cursors.pirate)?,
        hand:                   cursor_from_raw_cursor(raw_cursors.hand)?,
        arrow_right:            cursor_from_raw_cursor(raw_cursors.arrow_right)?,
        mirrored_pointer:       cursor_from_raw_cursor(raw_cursors.mirrored_pointer)?,
        arrow_right_stop:       cursor_from_raw_cursor(raw_cursors.arrow_right_stop)?,
        resize_nesw:            cursor_from_raw_cursor(raw_cursors.resize_nesw)?,
        resize_nwse:            cursor_from_raw_cursor(raw_cursors.resize_nwse)?,
        resize_horizontal:      cursor_from_raw_cursor(raw_cursors.resize_horizontal)?,
        resize_vertical:        cursor_from_raw_cursor(raw_cursors.resize_vertical)?,
        text:                   cursor_from_raw_cursor(raw_cursors.text)?,
        arrow_top_left:         cursor_from_raw_cursor(raw_cursors.arrow_top_left)?,
        arrow_top_right:        cursor_from_raw_cursor(raw_cursors.arrow_top_right)?,
        arrow_top_stop:         cursor_from_raw_cursor(raw_cursors.arrow_top_stop)?,
        arrow_up:               cursor_from_raw_cursor(raw_cursors.arrow_up)?,
        vertical_text:          cursor_from_raw_cursor(raw_cursors.vertical_text)?,
        zoom_in:                cursor_from_raw_cursor(raw_cursors.zoom_in)?,
        zoom_out:               cursor_from_raw_cursor(raw_cursors.zoom_out)?,
    };

    Ok(final_cursors)
}
