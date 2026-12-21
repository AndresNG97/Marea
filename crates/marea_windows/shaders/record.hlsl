// Converts captured RGB to BT.709 limited range, blending the end of the loop into its start.
cbuffer Blend : register(b0) {
    float4 uv_transform;
    float4 blend; // x = weight of the second image
};
Texture2D<float4> current : register(t0);
Texture2D<float4> loop_start : register(t1);
SamplerState linear_clamp : register(s0);

struct Vertex {
    float4 position : SV_Position;
    float2 uv : TEXCOORD;
};

static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);

float3 colour(float2 uv) {
    float3 now = current.Sample(linear_clamp, uv).rgb;
    return blend.x > 0 ? lerp(now, loop_start.Sample(linear_clamp, uv).rgb, blend.x) : now;
}

float ps_luma(Vertex v) : SV_Target {
    return (16.0 + 219.0 * dot(colour(v.uv), LUMA)) / 255.0;
}

float2 ps_chroma(Vertex v) : SV_Target {
    float3 rgb = colour(v.uv);
    float y = dot(rgb, LUMA);
    return (128.0 + 224.0 * float2((rgb.b - y) / 1.8556, (rgb.r - y) / 1.5748)) / 255.0;
}
