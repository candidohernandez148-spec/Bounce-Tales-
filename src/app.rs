    pub fn option_items(from_pause: bool) -> Vec<OptionItem> {
        let mut v = vec![OptionItem::Music, OptionItem::Sound];
        // Android is always immersive/fullscreen; Miniquad ignores window
        // fullscreen changes on this platform, so don't show a dead setting.
        if !cfg!(target_os = "android") {
            v.push(OptionItem::Fullscreen);
        }
        if !from_pause {
            v.push(OptionItem::Reset);
        }
        v.push(OptionItem::Back);
        v
    }