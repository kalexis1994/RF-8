# Modern Jupiter · first row

The [Roland Librarian index](https://www.puresimplicity.net/~oneeyedcat/music/jup8_samples.html)
lists JP PWM Brass third in Factory 1. The [Roland Cloud walkthrough](https://youtu.be/2ACvI70f2Wk)
shows the software instrument's Preset 1. Its A1–A8 occupy D1–D8 here because A1–C8 are already in use.
The [1981 panel sheets](factory_programs.md) keep their own addresses 11–88.
Only this first row of the modern bank has been reconstructed.

| RF-8 | Video | Program | Interpretation |
| --- | --- | --- | --- |
| D1 | [0:18](https://youtu.be/2ACvI70f2Wk?t=18) | Jupiter Glide | VCO-2 rises toward 4′ against a 16′ pulse. [Glide and chord checks](jupiter_glide.md). |
| D2 | [0:48](https://youtu.be/2ACvI70f2Wk?t=48) | Jupiter Str | Two 8-foot oscillators, 12 dB slope, slow ENV-2 attack. [Chord measurements](jupiter_strings.md). |
| D3 | [1:18](https://youtu.be/2ACvI70f2Wk?t=78) | JP PWM Brass | ENV-1 shapes both pulse width and filter cutoff. [Chord measurements](jp_pwm_brass.md). |
| D4 | [1:53](https://youtu.be/2ACvI70f2Wk?t=113) | JP Arpeggio | One octave up pattern, resonant filter under ENV-2. Local tempo and division are estimates. |
| D5 | [2:23](https://youtu.be/2ACvI70f2Wk?t=143) | Poly Stack | Octave pulses, fast ENV-1, low ENV-2 sustain. |
| D6 | [2:58](https://youtu.be/2ACvI70f2Wk?t=178) | 1964 SciWiFi | Mono, sync, strong tracking and resonance, no release. The display spells the name differently from the index. |
| D7 | [3:08](https://youtu.be/2ACvI70f2Wk?t=188) | Ba-Bass | Mono, hard sync, envelope PWM, short release. |
| D8 | [3:23](https://youtu.be/2ACvI70f2Wk?t=203) | Siren's Chant | Mono, VCO-1 dominant, delayed filter motion and sustained ENV-2. |

## Reading A3

The name and main settings agree across the views around 1:08, 1:18 and 1:43.
The endpoints of the faders span about 56 pixels in a 1080p frame. Measure
the cap stripe from the bottom and use the midline as zero for bipolar controls.
Approximate ENV-1 ADSR travel is 43/46/0/36 percent and ENV-2 is 0/73/58/39.
The PWM selector appears closest to E1+, with the amount near maximum.
Cutoff is about one third, resonance and HPF are down, and filter ENV modulation
is about 79% above neutral. The 18 dB position selects the third integrator
of the RF-8 cascade. Feedback still comes from stage four. Host codes 0 and 1
keep the 12 and 24 dB responses. Code 2 adds the software-only 18 dB choice.

The [0.41 calibration](jp_pwm_brass.md) uses the screen as a starting point.
The longer ENV-1 decay keeps the upper harmonics audible after the attack.

For a listening check, hold a middle C, then reduce PWM amount to zero and
retrigger. Restore D3 and try the same with filter ENV modulation.
The processor test checks that each control changes the audio independently.

## Limits

These are [RF-8 settings](../programs/modern.json) estimated from the screen.
Small rotary markers, PWM detents, fine tuning and nonlinear time scales
are uncertain. The two oscillator levels become one relative mix. Output
levels are balanced against the other RF-8 banks. Unsupported waveforms
use the nearest available shape. The optional RF-8 stereo monitor adds width and a separate
echo control for D1. The exact software effects, tone control and
tempo-synced LFO are outside this translation. No factory data, audio or
frames are included. See the [D1 chord comparison](jupiter_glide.md) for
the measured differences from Roland Cloud and the limits of that comparison.
