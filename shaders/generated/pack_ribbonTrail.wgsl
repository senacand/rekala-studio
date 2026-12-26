var<private> in_u002e_var_u002e_TEXCOORD0_1: vec4<f32>;
var<private> in_u002e_var_u002e_TEXCOORD1_1: f32;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e6 = in_u002e_var_u002e_TEXCOORD0_1;
    let _e7 = in_u002e_var_u002e_TEXCOORD1_1;
    let _e10 = (-(_e7) * _e7);
    let _e17 = (_e6.w * (exp((_e10 * 12f)) + (0.45f * exp((_e10 * 2.7f)))));
    let _e23 = (vec4<f32>(_e6.x, _e6.y, _e6.z, _e17).xyz * _e17);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e23.x, _e23.y, _e23.z, _e17);
    return;
}

@fragment 
fn fs_main(@location(0) in_u002e_var_u002e_TEXCOORD0_: vec4<f32>, @location(1) in_u002e_var_u002e_TEXCOORD1_: f32) -> @location(0) vec4<f32> {
    in_u002e_var_u002e_TEXCOORD0_1 = in_u002e_var_u002e_TEXCOORD0_;
    in_u002e_var_u002e_TEXCOORD1_1 = in_u002e_var_u002e_TEXCOORD1_;
    fs_main_1();
    let _e5 = out_u002e_var_u002e_SV_Target;
    return _e5;
}
