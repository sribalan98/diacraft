//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18, never a tracing. The convention's energy triangle is solid for a hydraulic part and open for a pneumatic one (the menu's Pneumatic or Hydraulic item turns it); a
//! one-dimensional part's places are shares of its line's frame.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        // Pump: the triangle points out; motor: in; pump-motor: both (Machine 1, 2, 3; 0 is a pump).
        "me-fluid-power-equipment.pump-motor-simple" | "me-fluid-power-equipment.pump-motor-1" | "me-fluid-power-equipment.pump-motor-2" => {
            "M 0 .5 L .25 .5; M .75 .5 L 1 .5; C .5 .5 .25; {OR(User.Pneumatic=1,User.Machine=2)}S .45 .74 .55 .74 .5 .96; {OR(User.Pneumatic=0,User.Machine=2)}~G .45 .74 .55 .74 .5 .96; \
             {OR(User.Pneumatic=1,User.Machine<2)}S .45 .96 .55 .96 .5 .74; {OR(User.Pneumatic=0,User.Machine<2)}~G .45 .96 .55 .96 .5 .74; M .36 .2 L .64 .8; M .58 .72 L .64 .8 L .65 .7"
        }
        "me-fluid-power-equipment.air-compressor" => "M .75 .5 L 1 .5; C .5 .5 .25; ~G .45 .74 .55 .74 .5 .96",
        "me-fluid-power-equipment.actuator-semi-rotary" => {
            "M 0 .75 L .3 .75; M 1 .6 L .7 .6; C .5 .55 .2; {User.Hydraulic=1}~G .45 .75 .55 .75 .5 .55; {User.Hydraulic<>1}S .45 .75 .55 .75 .5 .55; M .3 .15 A .7 .15 .5 .05"
        }
        "me-fluid-power-equipment.drive-unit" => {
            "R 0 0 1 1; ~C .25 .5 .2; M .17 .4 L .17 .6 L .25 .5 L .33 .6 L .33 .4; ~C .75 .5 .2; M .45 .5 L .55 .5; {User.Pneumatic=1}S .71 .55 .79 .55 .75 .68; {User.Pneumatic<>1}~G .71 .55 .79 .55 .75 .68"
        }
        "me-fluid-power-equipment.single-acting" => {
            "R 0 0 .75 1; M .3 0 L .3 1; M .3 .5 L 1.2 .5; {User.Spring<>1}M .05 .5 L .1 .8 L .15 .2 L .2 .8 L .25 .5; {User.Spring<>2}M .35 .5 L .42 .8 L .5 .2 L .58 .8 L .65 .5; M .05 0 L .05 -.25"
        }
        "me-fluid-power-equipment.double-acting" | "me-fluid-power-equipment.double-acting-magnetic" => {
            "R 0 0 .75 1; M .3 0 L .3 1; M .3 .5 L 1.2 .5; M .05 0 L .05 -.25; M .7 0 L .7 -.25; {User.Cushion<2}~R .3 .35 .38 .65; {User.Cushion<>3}~R .22 .35 .3 .65; {User.Adjustable=0}M .2 .2 L .4 .8"
        }
        "me-fluid-power-equipment.double-ended" => {
            "R .1 0 .9 1; M .5 0 L .5 1; M -.4 .5 L 1.4 .5; M .15 0 L .15 -.25; M .85 0 L .85 -.25; {User.Cushion<2}~R .5 .35 .58 .65; {User.Cushion<>3}~R .42 .35 .5 .65"
        }
        "me-fluid-power-equipment.telescopic" => {
            "R 0 0 .7 1; M .2 0 L .2 1; R .2 .25 .95 .75; M .5 .25 L .5 .75; M .5 .5 L 1.5 .5; M .05 0 L .05 -.25"
        }
        "me-fluid-power-equipment.actuator" => "R 0 0 1 1; M 0 .5 L 1 .5; M .05 0 L .05 -.25; M .95 0 L .95 -.25",
        "me-fluid-power-equipment.intensifier" => {
            "R 0 0 .5 1; R .5 .25 1 .75; M .25 0 L .25 1; M .25 .5 L .75 .5; M .75 .25 L .75 .75; M .1 0 L .1 -.25; M .9 .25 L .9 -.25"
        }
        "me-fluid-power-equipment.actuator-intensifier" => {
            "R 0 0 .5 1; R .5 .25 1 .75; M .25 0 L .25 1; M .25 .5 L 1.25 .5; M .3 0 L .3 -.25; M .7 .25 L .7 -.25"
        }
        "me-fluid-power-equipment.accumulator" => {
            "M .9 .5 L 1 .5; M .2 .1 L .8 .1 A .8 .9 .9 .5 L .2 .9 A .2 .1 .1 .5 Z; M .5 .1 L .5 .9; {User.Indication<>2}M .55 .5 L .6 .8 L .65 .2 L .7 .8 L .75 .2 L .8 .5; \
             {User.Indication<>3}S .2 .4 .3 .5 .2 .6; {User.Indication<>4}~R .2 .3 .35 .7"
        }
        "me-fluid-power-equipment.air-receiver" => "M 0 .5 L .1 .5; M .9 .5 L 1 .5; M .2 .1 L .8 .1 A .8 .9 .9 .5 L .2 .9 A .2 .1 .1 .5 Z",
        "me-fluid-power-equipment.energy-source" => {
            "M 0 .5 L .2 .5; M .8 .5 L 1 .5; ~C .5 .5 .15; D .5 .5 .04; {User.Hydraulic=1}~G .7 .3 .7 .7 .9 .5; {User.Hydraulic<>1}S .7 .3 .7 .7 .9 .5"
        }
        "me-fluid-power-equipment.energy-source-1" => {
            "M .75 .5 L 1 .5; C .5 .5 .25; M .4 .3 L .4 .7 L .5 .5 L .6 .7 L .6 .3; {User.NonElectric<>1}M .25 .5 L .1 .5"
        }
        "me-fluid-power-equipment.vented-reservoir" => "M 0 1 L 0 0 L 1 0 L 1 1; M .5 1 L .5 .3; M 1 .25 L .8 .25",
        "me-fluid-power-equipment.sealed-reservoir" => "R 0 0 .8 1; M .8 .5 L 1 .5; M .8 .425 L 1 .425; M .8 .575 L 1 .575",
        "me-fluid-power-equipment.drain" => {
            "M 0 .5 L .6 .5; M .6 1 L .6 0 L 1 0 L 1 1; {User.Inlet<>1}M .6 .5 L .8 .5 L .8 .8; {User.Inlet=1}M .6 .5 L .8 .5 L .8 .2; {User.Line<>1}M .6 .35 L 1 .35"
        }
        "me-fluid-power-equipment.filter" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; G .3 .5 .5 1 .7 .5 .5 0; M .5 .05 L .5 .25; M .5 .4 L .5 .6; M .5 .75 L .5 .95; {User.Element<>2}~R .44 .7 .56 .85; {User.Element<>3}M .7 .5 L .85 .85"
        }
        "me-fluid-power-equipment.separator" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; G .3 .5 .5 1 .7 .5 .5 0; M .45 .1 L .55 .1 L .5 0; {User.WithoutFilter=1}M .5 .4 L .5 .6; {User.ManuallyDrained=1}M .5 0 L .5 -.3"
        }
        "me-fluid-power-equipment.air-dryer-lubricator" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; G .3 .5 .5 1 .7 .5 .5 0; {User.AirDryer=1}M .42 .7 L .58 .7; {User.AirDryer<>1}S .44 .3 .56 .3 .5 .5"
        }
        "me-fluid-power-equipment.air-service-unit" => {
            "R 0 0 1 1; M 0 .5 L .1 .5; G .1 .5 .25 .85 .4 .5 .25 .15; M .4 .5 L .6 .5; ~R .45 .3 .55 .7; G .6 .5 .75 .85 .9 .5 .75 .15; M .9 .5 L 1 .5"
        }
        "me-fluid-power-equipment.heat-exchanger" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; G .3 .5 .5 1 .7 .5 .5 0; {User.Temperature>1}M .5 .7 L .5 1.2; {User.Temperature<>2}M .5 .3 L .5 -.2; {User.Flow=3}M .4 .38 L .6 .38; \
             {User.Flow=3}M .4 .62 L .6 .62"
        }
        "me-fluid-power-equipment.silencer" => "M 0 .5 L .3 .5; R .3 .2 .7 .8; M .7 .35 L .8 .35; M .7 .5 L .8 .5; M .7 .65 L .8 .65",
        "me-fluid-power-equipment.pressure-gauge" => "M 0 .5 L .25 .5; ~C .375 .5 .125; M .3 .3 L .45 .7; {User.Meter<>3}M .375 0 L .375 .25",
        "me-fluid-power-equipment.thermometer" => "M 0 .5 L .25 .5; ~C .375 .5 .125; M .375 .35 L .375 .65; ~C .375 .32 .02",
        "me-fluid-power-equipment.flow-indicator" => "M 0 .5 L .25 .5; ~C .375 .5 .125; M .32 .5 L .43 .5 L .4 .62",
        "me-fluid-power-equipment.flowmeter" => {
            "M 0 .5 L .3 .5; M .7 .5 L 1 .5; ~C .5 .5 .19; M .35 .5 L .65 .5; M .58 .58 L .65 .5 L .58 .42; {User.Integrating=0}M .45 .8 L .55 .8"
        }
        "me-fluid-power-equipment.tachometer" => {
            "M 0 .6 L .3 .6; M 0 .4 L .3 .4; M .7 .6 L 1 .6; M .7 .4 L 1 .4; ~C .5 .5 .19; M .4 .3 L .6 .7; M .55 .68 L .6 .7 L .61 .63"
        }
        "me-fluid-power-equipment.switch-transducer" => {
            "R 0 0 1 1; M .3 1 L .35 1.15 L .45 .95 L .55 1.15 L .65 .95 L .7 1; D .25 .4 .05; D .5 .4 .05; D .75 .4 .05; M .25 .4 L .5 .6; M 0 .6 L -.5 .6"
        }
        "me-fluid-power-equipment.pulse-counter-1" => "R 0 0 1 1; M 0 .5 L -.5 .5; M .3 .3 L .3 .7; M .45 .3 L .45 .7; M .6 .3 L .6 .7",
        "me-fluid-power-equipment.pulse-counter-2" => {
            "R 0 0 1 1; M 0 .5 L -.35 .5; M .857 0 L .857 -.4; M .3 .3 L .3 .7; M .45 .3 L .45 .7; M .6 .3 L .6 .7"
        }
        _ => "",
    }
}
