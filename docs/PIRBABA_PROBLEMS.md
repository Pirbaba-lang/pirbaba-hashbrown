# Pirbaba problems faced building pirbaba-hashbrown

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All on
Pirbaba **0.13.1** unless stated. Problems are numbered
HB1, HB2, ... in the order faced.

Step 1 status: see below. Known limits inherited from
pirbaba-clap/pirbaba-syn that shaped this design (not
re-reported as HB entries): CL1 no type alias (type names
stay English), CL36 impl-method cap (lean std imports,
202 own methods), CL45 boraddo contents unspecified
(explicit zeroing), CL52 1 MB module cap (lib is far below).
