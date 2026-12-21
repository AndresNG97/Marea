// Draws one decoded NV12 frame. The colour matrix comes from the video itself.
cbuffer Frame : register(b0) {
    float4 uv_transform; // scale.xy, offset.xy
    float4 to_red;
    float4 to_green;
    float4 to_blue;
};
Texture2DArray<float> luma : register(t0);
Texture2DArray<float2> chroma : register(t1);
SamplerState linear_clamp : register(s0);

struct Vertex {
    float4 position : SV_Position;
    float2 uv : TEXCOORD;
};

Vertex vs_main(uint id : SV_VertexID) {
    Vertex v;
    float2 corner = float2((id << 1) & 2, id & 2);
    v.position = float4(corner * float2(2, -2) + float2(-1, 1), 0, 1);
    v.uv = corner * uv_transform.xy + uv_transform.zw;
    return v;
}

float4 ps_main(Vertex v) : SV_Target {
    float4 yuv = float4(luma.Sample(linear_clamp, float3(v.uv, 0)), chroma.Sample(linear_clamp, float3(v.uv, 0)), 1);
    return float4(dot(yuv, to_red), dot(yuv, to_green), dot(yuv, to_blue), 1);
}
