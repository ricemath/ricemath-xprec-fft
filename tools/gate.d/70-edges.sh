step "Pins, edge inputs, laws and names of the plain functions"
cargo test --offline --locked -q --test plain_api --test edge_inputs --test properties --test api_names
