use crate::{Budget, Heat, Quality, Why};

impl Budget {
    pub fn limit(&self) -> (Quality, Why) {
        let (start, why) = match () {
            _ if self.saver => (Quality::Q1, Why::Saver),
            _ if self.on_battery => (Quality::Q2, Why::Battery),
            _ => (Quality::Q3, Why::Full),
        };
        match self.heat {
            Heat::Cool => (start, why),
            Heat::Warm => (start.lower(), Why::Heat),
            Heat::Hot => (Quality::Q0, Why::Heat),
        }
    }

    pub fn steady(&self) -> Quality {
        self.choose(self.limit()).0
    }

    pub fn raises(&self) -> bool {
        !self.on_battery && !self.saver && self.heat == Heat::Cool
    }
}
