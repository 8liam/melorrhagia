struct ImageVOut {
    float4 pos      [[position]];
    float2 pt;
    float2 uv;
    uint   iid      [[flat]];
    float3 dark     [[flat]];
    float3 base     [[flat]];
    float3 light    [[flat]];
};

