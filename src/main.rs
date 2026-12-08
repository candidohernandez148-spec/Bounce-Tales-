fn window_conf() -> Conf {
    let opts = options();
    Conf {
        icon: window_icon(),
        window_title: "Bounce Tales".to_owned(),
        window_width: (SCREEN_W * opts.scale) as i32,
        window_height: (SCREEN_H * opts.scale) as i32,
        // Android uses the full device surface; the 240x320 game viewport is
        // scaled and letterboxed by the renderer instead of resizing a window.
        window_resizable: !cfg!(target_os = "android"),
        high_dpi: cfg!(target_os = "android"),
        fullscreen: cfg!(target_os = "android"),
        ..Default::default()
    }
}