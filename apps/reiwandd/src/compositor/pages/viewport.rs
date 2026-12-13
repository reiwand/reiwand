use super::super::state::State;

const SCREEN: u32 = 1920;
const SMALLEST: u32 = 4;

impl State {
    pub(super) fn screen(&self) -> u32 {
        let real = self.outputs.iter().filter(|(name, _)| !name.starts_with("preview:"));
        real.map(|(_, o)| o.size.0.max(o.size.1)).filter(|edge| *edge > 0).max().unwrap_or(SCREEN)
    }
}

pub(super) fn viewport(name: &str, size: (u32, u32), screen: u32) -> ((u32, u32), f64) {
    if !name.starts_with("preview:") {
        return (size, 1.0);
    }
    let times = screen.div_ceil(size.0.max(size.1).max(1)).clamp(1, SMALLEST);
    ((size.0 * times, size.1 * times), 1.0 / f64::from(times))
}

#[cfg(test)]
mod tests {
    use super::viewport;

    #[test]
    fn a_preview_lays_the_page_out_on_a_real_screen_and_draws_it_at_its_own_size() {
        let (page, scale) = viewport("preview:1-1", (640, 360), 1920);
        assert_eq!(
            (page, scale),
            ((1920, 1080), 1.0 / 3.0),
            "the page is laid out at the size of the stream"
        );
        let drawn = ((f64::from(page.0) * scale).round(), (f64::from(page.1) * scale).round());
        assert_eq!(drawn, (640.0, 360.0), "the frames are not the size of the stream");
        assert_eq!(viewport("preview:1-2", (320, 180), 3840), ((1280, 720), 0.25));
        assert_eq!(viewport("preview:1-3", (2560, 1440), 1920), ((2560, 1440), 1.0));
        assert_eq!(viewport("DP-1", (1280, 720), 3840), ((1280, 720), 1.0), "a real screen changed size");
    }
}
