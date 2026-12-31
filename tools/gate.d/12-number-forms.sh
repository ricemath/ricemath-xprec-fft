# Number forms: the _f32 and _ratio forms of each public function.
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
