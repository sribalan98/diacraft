//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing. A side view: the head at the left, the shank as two lines with the thread's root lines and a broken centre line (Simplified leaves those out); a top view
//! along the axis: the head's outline round the shank's circle with a centre cross (Hide Hidden Detail leaves the cross out).

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-fasteners-1.square-head" => {
            "R 0 0 .2 1; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.square-head-top" => {
            "R 0 0 1 1; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5"
        }
        "me-fasteners-1.hex-head" => {
            "R 0 0 .2 1; M 0 .3 L .2 .3; M 0 .7 L .2 .7; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.hex-head-top" => {
            "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5"
        }
        "me-fasteners-1.hex-socket" => {
            "R 0 .05 .22 .95; {User.HideHiddenDetail=1}M 0 .35 L .12 .35 L .12 .65 L 0 .65; M 0.22 .2 L 1 .2 L 1 .8 L 0.22 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.hex-socket-top" => {
            "C .5 .5 .5; ~G .4 .33 .6 .33 .7 .5 .6 .67 .4 .67 .3 .5; {User.HideHiddenDetail=1}M .5 .05 L .5 .25; {User.HideHiddenDetail=1}M .5 .75 L .5 .95"
        }
        "me-fasteners-1.hex-shoulder" => {
            "R 0 .05 .15 .95; R .15 .15 .55 .85; M .55 .25 L 1 .25 L 1 .75 L .55 .75; {User.HideHiddenDetail=1}M 0 .35 L .1 .35 L .1 .65 L 0 .65"
        }
        "me-fasteners-1.shoulder-slotted" => {
            "M 0 .1 L .15 .1 L .15 .9 L 0 .9 Z; R .15 .2 .55 .8; M .55 .28 L 1 .28 L 1 .72 L .55 .72; M 0 .45 L .06 .45; M 0 .55 L .06 .55"
        }
        "me-fasteners-1.wing-screw" => {
            "G 0 0 .2 .3 .2 .7 0 1 .08 .5; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.wing-screw-top" => "~R .3 .35 .7 .65; G 0 .4 .3 .4 .3 .6 0 .6; G 1 .4 .7 .4 .7 .6 1 .6; ~C .5 .5 .1",
        "me-fasteners-1.panhead-slotted" => {
            "M 0 .1 L .17 .1 A .17 .9 .2 .5 L 0 .9 Z; M 0 .45 L .07 .45; M 0 .55 L .07 .55; M 0.18 .2 L 1 .2 L 1 .8 L 0.18 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.panhead-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.roundhead-slotted" => {
            "M .2 .05 A .2 .95 0 .5 Z; M 0 .45 L .1 .45; M 0 .55 L .1 .55; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.roundhead-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.countersunk-slotted" => {
            "G 0 0 .15 .3 .15 .7 0 1; M 0 .45 L .06 .45; M 0 .55 L .06 .55; M 0.15 .2 L 1 .2 L 1 .8 L 0.15 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.countersunk-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.raised-ck-slotted" => {
            "M 0 0 A 0 1 -.08 .5 L .15 .7 L .15 .3 Z; M -.05 .45 L .04 .45; M -.05 .55 L .04 .55; M 0.15 .2 L 1 .2 L 1 .8 L 0.15 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.raised-ck-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.fillister-slotted" => {
            "G 0 .1 .2 .05 .2 .95 0 .9; M 0 .45 L .08 .45; M 0 .55 L .08 .55; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.fillister-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.cheese-head-slotted" => {
            "R 0 .1 .2 .9; M 0 .45 L .08 .45; M 0 .55 L .08 .55; M 0.2 .2 L 1 .2 L 1 .8 L 0.2 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.cheese-head-top" => {
            "C .5 .5 .5; ~C .5 .5 .2; {User.HideHiddenDetail=1}M .5 .1 L .5 .9; {User.HideHiddenDetail=1}M .1 .5 L .9 .5; M .1 .45 L .9 .45; M .1 .55 L .9 .55"
        }
        "me-fasteners-1.panhead-type-z-cross-recess" => {
            "M 0 .1 L .17 .1 A .17 .9 .2 .5 L 0 .9 Z; {User.HideHiddenDetail=1}M 0 .35 L .08 .5 L 0 .65; M 0.18 .2 L 1 .2 L 1 .8 L 0.18 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.raised-ck-type-z-cross-recess" => {
            "M 0 0 A 0 1 -.08 .5 L .15 .7 L .15 .3 Z; {User.HideHiddenDetail=1}M -.05 .35 L .05 .5 L -.05 .65; M 0.15 .2 L 1 .2 L 1 .8 L 0.15 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.countersunk-type-z-cross-recess" => {
            "G 0 0 .15 .3 .15 .7 0 1; {User.HideHiddenDetail=1}M 0 .35 L .07 .5 L 0 .65; M 0.15 .2 L 1 .2 L 1 .8 L 0.15 .8; {User.Simplified=1}M .7 .3 L 1 .3; {User.Simplified=1}M .7 .7 L 1 .7; {User.Simplified=1}M .7 .2 L .7 .8; {User.Simplified=1}M -.03 .5 L .3 .5; {User.Simplified=1}M .36 .5 L .4 .5; {User.Simplified=1}M .46 .5 L 1.03 .5"
        }
        "me-fasteners-1.type-z-cross-recess-top-1" => {
            "C .5 .5 .5; M .5 .25 L .5 .75; M .25 .5 L .75 .5; M .44 .3 L .44 .7; M .56 .3 L .56 .7; M .3 .44 L .7 .44; M .3 .56 L .7 .56"
        }
        "me-fasteners-1.type-z-cross-recess-top-2" => "C .5 .5 .5; M .5 .25 L .5 .75; M .25 .5 L .75 .5; M .38 .38 L .62 .62; M .38 .62 L .62 .38",
        "me-fasteners-1.square-nut" => "R 0 0 1 1; {User.HideHiddenDetail=1}M .3 0 L .3 1; {User.HideHiddenDetail=1}M .7 0 L .7 1",
        "me-fasteners-1.square-nut-top" => "R 0 0 1 1; ~C .5 .5 .25; {User.AlternateShape=1}~C .5 .5 .3",
        "me-fasteners-1.hex-nut" => {
            "R 0 0 1 1; M .25 0 L .25 1; M .75 0 L .75 1; M 0 .9 A .25 .9 .125 .97; M .75 .9 A 1 .9 .875 .97; {User.HideHiddenDetail=1}M .35 0 L .35 1; {User.HideHiddenDetail=1}M .65 0 L .65 1"
        }
        "me-fasteners-1.hex-nut-top" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; ~C .5 .5 .25; {User.AlternateShape=0}~C .5 .5 .43",
        "me-fasteners-1.hex-jam-nut" => {
            "R 0 .25 1 .75; M .25 .25 L .25 .75; M .75 .25 L .75 .75; {User.HideHiddenDetail=1}M .35 .25 L .35 .75; {User.HideHiddenDetail=1}M .65 .25 L .65 .75"
        }
        "me-fasteners-1.hex-cap-nut" => {
            "M 0 0 L 1 0 L 1 .6 L 0 .6 Z; M 0 .6 A 1 .6 .5 1; M .25 0 L .25 .6; M .75 0 L .75 .6; {User.HideHiddenDetail=1}M .35 0 L .35 .5; {User.HideHiddenDetail=1}M .65 0 L .65 .5"
        }
        "me-fasteners-1.wing-nut-1" => {
            "R .3 0 .7 .5; G .3 .2 0 1 .15 1 .3 .5; G .7 .2 1 1 .85 1 .7 .5; {User.HideHiddenDetail=1}M .4 0 L .4 .5; {User.HideHiddenDetail=1}M .6 0 L .6 .5"
        }
        "me-fasteners-1.wing-nut-2" => {
            "R .2 0 .8 .5; G .35 .5 .65 .5 .6 1 .4 1; {User.HideHiddenDetail=1}M .4 0 L .4 .5; {User.HideHiddenDetail=1}M .6 0 L .6 .5"
        }
        "me-fasteners-1.wing-nut-top" => {
            "C .5 .5 .25; G .25 .4 0 .3 0 .7 .25 .6; G .75 .4 1 .3 1 .7 .75 .6; ~C .5 .5 .12; {User.AlternateShape=1}~C .5 .5 .16"
        }
        _ => "",
    }
}
