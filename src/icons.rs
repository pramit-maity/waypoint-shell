//! Small single-colour vector symbols for the desktop chrome.
use gpui::*;
pub fn icon(name: &str, n: f32, color: u32) -> Svg {
    let path = match name {
        "waypoint" => "M12 2a10 10 0 1 0 .01 0M17 7l-3.5 6.5L7 17l3.5-6.5zM10.5 10.5l3 3",
        "back" => "M20 12H4m7-7-7 7 7 7",
        "forward" => "M4 12h16m-7-7 7 7-7 7",
        "reload" => "M20 11a8.2 8.2 0 1 0-2.5 7M20 4v7h-7",
        "home" => "M3 10l9-8 9 8v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z",
        "lock" => "M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2M8 10V7a4 4 0 0 1 8 0v3m-4 4v3",
        "globe" => "M12 2a10 10 0 1 0 .01 0M2 12h20M12 2c-6 5-6 15 0 20 6-5 6-15 0-20",
        "plus" => "M12 5v14M5 12h14",
        "minus" => "M5 12h14",
        "max" => "M5 5h14v14H5z",
        "close" => "M6 6l12 12M18 6 6 18",
        "star" => "M12 2l3 6.4 7 .9-5.2 5 .9 7-5.7-3.2-5.7 3.2.9-7-5.2-5 7-.9z",
        "shield" => "M12 2l8 3v6c0 6-4 9-8 11-4-2-8-5-8-11V5zM8.5 12l2.5 2.5 5-5",
        "shield-off" => "M12 2l8 3v6c0 6-4 9-8 11-4-2-8-5-8-11V5z",
        "pin" => "M14 3l7 7-3 1-4 4v4l-9-9h4l4-4zM9.5 14.5 3 21",
        "download" => "M12 3v12M7 10l5 5 5-5M4 16v3q0 2 2 2h12q2 0 2-2v-3",
        "settings" => {
            "M9 4l1-2h4l1 2 2 1 2-.1 2.2 3.6L20 11v2l1.2 2.5-2.2 3.6-2-.1-2 1-1 2h-4l-1-2-2-1-2 .1-2.2-3.6L4 13v-2L2.8 8.5 5 4.9 7 5zM12 8.5a3.5 3.5 0 1 0 .01 0"
        }
        "search" => "M10.5 3a7.5 7.5 0 1 0 .01 0M16 16l5 5",
        "clock" => "M12 2a10 10 0 1 0 .01 0M12 6v6l4 2",
        "tune" => {
            "M3 7h4m4 0h10M3 17h10m4 0h4M9 4.7a2.3 2.3 0 1 0 .01 0M15 14.7a2.3 2.3 0 1 0 .01 0"
        }
        "news" => "M4 4h13v14q0 2 2 2H5q-2 0-2-2V4zM17 9h4v9q0 2-2 2M7 8h6M7 12h6M7 16h3",
        "check" => "M4 12l5 5L20 6",
        "right" => "M9 5l7 7-7 7",
        "left" => "M15 5l-7 7 7 7",
        "folder" => "M2 6q0-2 2-2h6l2 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z",
        "menu" => "M5 6h14M5 12h14M5 18h14",
        "private" => "M2 10q5-2 10 1 5-3 10-1v3q-1 6-6 5l-4-3-4 3q-5 1-6-5zM6 13l2 1m8 0 2-1",
        "photo" => {
            "M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2M3 16l5-5 5 5 2-2 6 6M15 6.5a2 2 0 1 0 .01 0"
        }
        "chat" => {
            "M4 4h16q2 0 2 2v9q0 2-2 2h-8l-6 4v-4H4q-2 0-2-2V6q0-2 2-2M7 10h.5M12 10h.5M17 10h.5"
        }
        "edit" => "M4 16l13-13 4 4L8 20l-5 1zM14 6l4 4",
        "video" => "M3 8q0-3 3-3h12q3 0 3 3v8q0 3-3 3H6q-3 0-3-3zM10 9l5 3-5 3z",
        "mail" => "M3 5h18v14H3zM3 6l9 7 9-7",
        "code" => "M7 7l-5 5 5 5m10-10 5 5-5 5M14 4l-4 16",
        "arrow" => "M5 19 19 5M6 5h13v13",
        _ => "M5 12h.5m6.25 0h.5m6.25 0h.5",
    };
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path fill="none" stroke="black" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.75" d="{path}"/></svg>"#
    );
    svg()
        .data(data.as_bytes())
        .size(px(n))
        .text_color(rgb(color))
        .flex_none()
}
