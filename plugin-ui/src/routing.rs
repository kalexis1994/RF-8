//! Physical positions are listed from top to bottom. Host values have a different order.
#[derive(Clone, Copy, PartialEq)]
pub enum Choice {
    Pitch,
    Pwm,
    Portamento,
    Slope,
}

impl Choice {
    pub fn positions(self) -> [(&'static str, u8); 3] {
        match self {
            Self::Slope => [("−12dB/OCT", 0), ("−18dB/OCT", 2), ("−24dB/OCT", 1)],
            Self::Portamento => [("UPPER ONLY", 2), ("OFF", 0), ("ON", 1)],
            Self::Pitch => [("VCO-1", 1), ("BOTH", 0), ("VCO-2", 2)],
            Self::Pwm => [("LFO", 0), ("MANUAL", 1), ("ENV-1", 2)],
        }
    }

    pub fn markup(self) -> String {
        let (x, label_x, anchor) = match self {
            Self::Portamento | Self::Slope => (0, 21, "start"),
            Self::Pitch => (62, 39, "end"),
            Self::Pwm => (13, 33, "start"),
        };
        let heading = match self {
            Self::Portamento | Self::Slope => "",
            Self::Pitch => {
                r#"<path class="ink" d="M-134 36V24h4M-54 36V24H62v91M58 108l4 7 4-7"/><text x="-94" y="26">FREQ MOD</text>"#
            }
            Self::Pwm => {
                r#"<text x="-53" y="64">PULSE WIDTH MOD</text><path class="ink" d="M-5 166h-11v104h-38v-14m-4 7 4-7 4 7"/>"#
            }
        };
        let labels = self
            .positions()
            .iter()
            .enumerate()
            .map(|(i, (label, _))| {
                let y = 127 + 43 * i;
                format!(
                    r#"<text x="{label_x}" y="{y}" style="text-anchor:{anchor}">{label}</text>"#
                )
            })
            .collect::<String>();
        format!(
            r##"{heading}<g transform="translate({x} 165)">
           <use href="#socket"/>
           <g class="angled"><use href="#toggle"/></g>
           <g class="straight"><circle r="10" fill="url(#steel)"/><circle cy="-1" r="9" fill="url(#machined)"/></g>
           </g>{labels}"##
        )
    }
}
