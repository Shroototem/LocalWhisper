#include "ggml-vulkan-shaders.hpp"

const uint64_t acc_f32_len = 7292;
const unsigned char acc_f32_data[] = "acc_f32";


const uint64_t add_f16_f16_f16_len = 5984;
const unsigned char add_f16_f16_f16_data[] = "add_f16_f16_f16";

const uint64_t add_f16_f16_f32_len = 5984;
const unsigned char add_f16_f16_f32_data[] = "add_f16_f16_f32";

const uint64_t add_f16_f32_f16_len = 5984;
const unsigned char add_f16_f32_f16_data[] = "add_f16_f32_f16";

const uint64_t add_f16_f32_f32_len = 5968;
const unsigned char add_f16_f32_f32_data[] = "add_f16_f32_f32";

const uint64_t add_f32_f16_f16_len = 5984;
const unsigned char add_f32_f16_f16_data[] = "add_f32_f16_f16";

const uint64_t add_f32_f16_f32_len = 5968;
const unsigned char add_f32_f16_f32_data[] = "add_f32_f16_f32";

const uint64_t add_f32_f32_f16_len = 5968;
const unsigned char add_f32_f32_f16_data[] = "add_f32_f32_f16";

const uint64_t add_f32_f32_f32_len = 5916;
const unsigned char add_f32_f32_f32_data[] = "add_f32_f32_f32";

const uint64_t add_rms_f16_f16_f16_len = 7512;
const unsigned char add_rms_f16_f16_f16_data[] = "add_rms_f16_f16_f16";

const uint64_t add_rms_f16_f16_f32_len = 7496;
const unsigned char add_rms_f16_f16_f32_data[] = "add_rms_f16_f16_f32";

const uint64_t add_rms_f16_f32_f16_len = 7496;
const unsigned char add_rms_f16_f32_f16_data[] = "add_rms_f16_f32_f16";

const uint64_t add_rms_f16_f32_f32_len = 7480;
const unsigned char add_rms_f16_f32_f32_data[] = "add_rms_f16_f32_f32";

const uint64_t add_rms_f32_f16_f16_len = 7496;
const unsigned char add_rms_f32_f16_f16_data[] = "add_rms_f32_f16_f16";

const uint64_t add_rms_f32_f16_f32_len = 7480;
const unsigned char add_rms_f32_f16_f32_data[] = "add_rms_f32_f16_f32";

const uint64_t add_rms_f32_f32_f16_len = 7480;
const unsigned char add_rms_f32_f32_f16_data[] = "add_rms_f32_f32_f16";

const uint64_t add_rms_f32_f32_f32_len = 7428;
const unsigned char add_rms_f32_f32_f32_data[] = "add_rms_f32_f32_f32";

const void * add_data[2][2][2] = {{{add_f32_f32_f32_data,add_f32_f32_f16_data,}, {add_f32_f16_f32_data,add_f32_f16_f16_data,}, }, {{add_f16_f32_f32_data,add_f16_f32_f16_data,}, {add_f16_f16_f32_data,add_f16_f16_f16_data,}, }, };
const uint64_t add_len[2][2][2] = {{{add_f32_f32_f32_len,add_f32_f32_f16_len,}, {add_f32_f16_f32_len,add_f32_f16_f16_len,}, }, {{add_f16_f32_f32_len,add_f16_f32_f16_len,}, {add_f16_f16_f32_len,add_f16_f16_f16_len,}, }, };
const void * add_rms_data[2][2][2] = {{{add_rms_f32_f32_f32_data,add_rms_f32_f32_f16_data,}, {add_rms_f32_f16_f32_data,add_rms_f32_f16_f16_data,}, }, {{add_rms_f16_f32_f32_data,add_rms_f16_f32_f16_data,}, {add_rms_f16_f16_f32_data,add_rms_f16_f16_f16_data,}, }, };
const uint64_t add_rms_len[2][2][2] = {{{add_rms_f32_f32_f32_len,add_rms_f32_f32_f16_len,}, {add_rms_f32_f16_f32_len,add_rms_f32_f16_f16_len,}, }, {{add_rms_f16_f32_f32_len,add_rms_f16_f32_f16_len,}, {add_rms_f16_f16_f32_len,add_rms_f16_f16_f16_len,}, }, };

const uint64_t add1_f16_f16_len = 4060;
const unsigned char add1_f16_f16_data[] = "add1_f16_f16";

const uint64_t add1_f16_f32_len = 4060;
const unsigned char add1_f16_f32_data[] = "add1_f16_f32";

const uint64_t add1_f32_f32_len = 3992;
const unsigned char add1_f32_f32_data[] = "add1_f32_f32";


const uint64_t add_id_f32_len = 2356;
const unsigned char add_id_f32_data[] = "add_id_f32";


const uint64_t arange_f32_len = 1208;
const unsigned char arange_f32_data[] = "arange_f32";


const uint64_t argmax_f32_len = 3168;
const unsigned char argmax_f32_data[] = "argmax_f32";


const uint64_t argsort_f32_len = 5656;
const unsigned char argsort_f32_data[] = "argsort_f32";


const uint64_t argsort_large_f32_len = 9992;
const unsigned char argsort_large_f32_data[] = "argsort_large_f32";


const uint64_t col2im_1d_bf16_len = 5212;
const unsigned char col2im_1d_bf16_data[] = "col2im_1d_bf16";

const uint64_t col2im_1d_f16_len = 2504;
const unsigned char col2im_1d_f16_data[] = "col2im_1d_f16";

const uint64_t col2im_1d_f32_len = 2452;
const unsigned char col2im_1d_f32_data[] = "col2im_1d_f32";


const uint64_t concat_i16_len = 5484;
const unsigned char concat_i16_data[] = "concat_i16";

const uint64_t concat_i32_len = 5452;
const unsigned char concat_i32_data[] = "concat_i32";

const uint64_t concat_i64_len = 5468;
const unsigned char concat_i64_data[] = "concat_i64";

const uint64_t concat_i8_len = 5484;
const unsigned char concat_i8_data[] = "concat_i8";


const uint64_t contig_cpy_bf16_f32_len = 5200;
const unsigned char contig_cpy_bf16_f32_data[] = "contig_cpy_bf16_f32";

const uint64_t contig_cpy_f16_f16_len = 3136;
const unsigned char contig_cpy_f16_f16_data[] = "contig_cpy_f16_f16";

const uint64_t contig_cpy_f16_f32_len = 3232;
const unsigned char contig_cpy_f16_f32_data[] = "contig_cpy_f16_f32";

const uint64_t contig_cpy_f32_bf16_len = 5296;
const unsigned char contig_cpy_f32_bf16_data[] = "contig_cpy_f32_bf16";

const uint64_t contig_cpy_f32_f16_len = 3232;
const unsigned char contig_cpy_f32_f16_data[] = "contig_cpy_f32_f16";

const uint64_t contig_cpy_f32_f32_len = 3116;
const unsigned char contig_cpy_f32_f32_data[] = "contig_cpy_f32_f32";

const uint64_t contig_cpy_f32_i32_len = 3212;
const unsigned char contig_cpy_f32_i32_data[] = "contig_cpy_f32_i32";

const uint64_t contig_cpy_i32_f32_len = 3212;
const unsigned char contig_cpy_i32_f32_data[] = "contig_cpy_i32_f32";


const uint64_t conv2d_dw_cwhn_f16_f32_len = 3940;
const unsigned char conv2d_dw_cwhn_f16_f32_data[] = "conv2d_dw_cwhn_f16_f32";

const uint64_t conv2d_dw_cwhn_f32_len = 3888;
const unsigned char conv2d_dw_cwhn_f32_data[] = "conv2d_dw_cwhn_f32";

const uint64_t conv2d_dw_whcn_f16_f32_len = 3820;
const unsigned char conv2d_dw_whcn_f16_f32_data[] = "conv2d_dw_whcn_f16_f32";

const uint64_t conv2d_dw_whcn_f32_len = 3768;
const unsigned char conv2d_dw_whcn_f32_data[] = "conv2d_dw_whcn_f32";


const uint64_t conv2d_f16_f32_len = 11740;
const unsigned char conv2d_f16_f32_data[] = "conv2d_f16_f32";

const uint64_t conv2d_f16_f32_cm1_len = 22300;
const unsigned char conv2d_f16_f32_cm1_data[] = "conv2d_f16_f32_cm1";

const uint64_t conv2d_f16_f32_cm2_len = 16024;
const unsigned char conv2d_f16_f32_cm2_data[] = "conv2d_f16_f32_cm2";

const uint64_t conv2d_f16_f32_unroll_len = 11740;
const unsigned char conv2d_f16_f32_unroll_data[] = "conv2d_f16_f32_unroll";

const uint64_t conv2d_f32_len = 11688;
const unsigned char conv2d_f32_data[] = "conv2d_f32";

const uint64_t conv2d_f32_cm1_len = 22260;
const unsigned char conv2d_f32_cm1_data[] = "conv2d_f32_cm1";

const uint64_t conv2d_f32_cm2_len = 15984;
const unsigned char conv2d_f32_cm2_data[] = "conv2d_f32_cm2";

const uint64_t conv2d_f32_unroll_len = 11688;
const unsigned char conv2d_f32_unroll_data[] = "conv2d_f32_unroll";

const uint64_t conv_transpose_2d_f16_f32_len = 11980;
const unsigned char conv_transpose_2d_f16_f32_data[] = "conv_transpose_2d_f16_f32";

const uint64_t conv_transpose_2d_f16_f32_cm1_len = 22856;
const unsigned char conv_transpose_2d_f16_f32_cm1_data[] = "conv_transpose_2d_f16_f32_cm1";

const uint64_t conv_transpose_2d_f16_f32_cm2_len = 16384;
const unsigned char conv_transpose_2d_f16_f32_cm2_data[] = "conv_transpose_2d_f16_f32_cm2";

const uint64_t conv_transpose_2d_f16_f32_unroll_len = 11980;
const unsigned char conv_transpose_2d_f16_f32_unroll_data[] = "conv_transpose_2d_f16_f32_unroll";

const uint64_t conv_transpose_2d_f32_len = 11928;
const unsigned char conv_transpose_2d_f32_data[] = "conv_transpose_2d_f32";

const uint64_t conv_transpose_2d_f32_cm1_len = 22816;
const unsigned char conv_transpose_2d_f32_cm1_data[] = "conv_transpose_2d_f32_cm1";

const uint64_t conv_transpose_2d_f32_cm2_len = 16344;
const unsigned char conv_transpose_2d_f32_cm2_data[] = "conv_transpose_2d_f32_cm2";

const uint64_t conv_transpose_2d_f32_unroll_len = 11928;
const unsigned char conv_transpose_2d_f32_unroll_data[] = "conv_transpose_2d_f32_unroll";


const uint64_t conv3d_f16_f32_len = 11920;
const unsigned char conv3d_f16_f32_data[] = "conv3d_f16_f32";

const uint64_t conv3d_f16_f32_cm1_len = 22984;
const unsigned char conv3d_f16_f32_cm1_data[] = "conv3d_f16_f32_cm1";

const uint64_t conv3d_f16_f32_cm2_len = 17804;
const unsigned char conv3d_f16_f32_cm2_data[] = "conv3d_f16_f32_cm2";

const uint64_t conv3d_f16_f32_unroll_len = 11920;
const unsigned char conv3d_f16_f32_unroll_data[] = "conv3d_f16_f32_unroll";

const uint64_t conv3d_f32_len = 11868;
const unsigned char conv3d_f32_data[] = "conv3d_f32";

const uint64_t conv3d_f32_cm1_len = 22944;
const unsigned char conv3d_f32_cm1_data[] = "conv3d_f32_cm1";

const uint64_t conv3d_f32_cm2_len = 17764;
const unsigned char conv3d_f32_cm2_data[] = "conv3d_f32_cm2";

const uint64_t conv3d_f32_unroll_len = 11868;
const unsigned char conv3d_f32_unroll_data[] = "conv3d_f32_unroll";


const uint64_t conv_transpose_1d_f32_len = 5196;
const unsigned char conv_transpose_1d_f32_data[] = "conv_transpose_1d_f32";


const uint64_t cpy_bf16_f32_len = 10112;
const unsigned char cpy_bf16_f32_data[] = "cpy_bf16_f32";

const uint64_t cpy_f16_f16_len = 4696;
const unsigned char cpy_f16_f16_data[] = "cpy_f16_f16";

const uint64_t cpy_f16_f32_len = 4728;
const unsigned char cpy_f16_f32_data[] = "cpy_f16_f32";

const uint64_t cpy_f32_bf16_len = 10152;
const unsigned char cpy_f32_bf16_data[] = "cpy_f32_bf16";

const uint64_t cpy_f32_f16_len = 4728;
const unsigned char cpy_f32_f16_data[] = "cpy_f32_f16";

const uint64_t cpy_f32_f32_len = 4676;
const unsigned char cpy_f32_f32_data[] = "cpy_f32_f32";

const uint64_t cpy_f32_i32_len = 4708;
const unsigned char cpy_f32_i32_data[] = "cpy_f32_i32";

const uint64_t cpy_i32_f32_len = 4708;
const unsigned char cpy_i32_f32_data[] = "cpy_i32_f32";


const uint64_t cpy_iq4_nl_f32_len = 11908;
const unsigned char cpy_iq4_nl_f32_data[] = "cpy_iq4_nl_f32";

const uint64_t cpy_q1_0_f32_len = 27620;
const unsigned char cpy_q1_0_f32_data[] = "cpy_q1_0_f32";

const uint64_t cpy_q2_0_f32_len = 15728;
const unsigned char cpy_q2_0_f32_data[] = "cpy_q2_0_f32";

const uint64_t cpy_q4_0_f32_len = 10576;
const unsigned char cpy_q4_0_f32_data[] = "cpy_q4_0_f32";

const uint64_t cpy_q4_1_f32_len = 10640;
const unsigned char cpy_q4_1_f32_data[] = "cpy_q4_1_f32";

const uint64_t cpy_q5_0_f32_len = 12996;
const unsigned char cpy_q5_0_f32_data[] = "cpy_q5_0_f32";

const uint64_t cpy_q5_1_f32_len = 12888;
const unsigned char cpy_q5_1_f32_data[] = "cpy_q5_1_f32";

const uint64_t cpy_q8_0_f32_len = 10812;
const unsigned char cpy_q8_0_f32_data[] = "cpy_q8_0_f32";


const uint64_t cpy_f32_iq4_nl_len = 13752;
const unsigned char cpy_f32_iq4_nl_data[] = "cpy_f32_iq4_nl";

const uint64_t cpy_f32_q1_0_len = 36456;
const unsigned char cpy_f32_q1_0_data[] = "cpy_f32_q1_0";

const uint64_t cpy_f32_q2_0_len = 35816;
const unsigned char cpy_f32_q2_0_data[] = "cpy_f32_q2_0";

const uint64_t cpy_f32_q4_0_len = 15236;
const unsigned char cpy_f32_q4_0_data[] = "cpy_f32_q4_0";

const uint64_t cpy_f32_q4_1_len = 15904;
const unsigned char cpy_f32_q4_1_data[] = "cpy_f32_q4_1";

const uint64_t cpy_f32_q5_0_len = 18756;
const unsigned char cpy_f32_q5_0_data[] = "cpy_f32_q5_0";

const uint64_t cpy_f32_q5_1_len = 17712;
const unsigned char cpy_f32_q5_1_data[] = "cpy_f32_q5_1";

const uint64_t cpy_f32_q8_0_len = 12596;
const unsigned char cpy_f32_q8_0_data[] = "cpy_f32_q8_0";

const uint64_t set_rows_f16_bf16_i32_len = 13656;
const unsigned char set_rows_f16_bf16_i32_data[] = "set_rows_f16_bf16_i32";

const uint64_t set_rows_f16_bf16_i64_len = 13676;
const unsigned char set_rows_f16_bf16_i64_data[] = "set_rows_f16_bf16_i64";

const uint64_t set_rows_f16_f16_i32_len = 5780;
const unsigned char set_rows_f16_f16_i32_data[] = "set_rows_f16_f16_i32";

const uint64_t set_rows_f16_f16_i64_len = 5800;
const unsigned char set_rows_f16_f16_i64_data[] = "set_rows_f16_f16_i64";

const uint64_t set_rows_f16_f32_i32_len = 5780;
const unsigned char set_rows_f16_f32_i32_data[] = "set_rows_f16_f32_i32";

const uint64_t set_rows_f16_f32_i64_len = 5800;
const unsigned char set_rows_f16_f32_i64_data[] = "set_rows_f16_f32_i64";

const uint64_t set_rows_f16_iq4_nl_i32_len = 15308;
const unsigned char set_rows_f16_iq4_nl_i32_data[] = "set_rows_f16_iq4_nl_i32";

const uint64_t set_rows_f16_iq4_nl_i64_len = 15328;
const unsigned char set_rows_f16_iq4_nl_i64_data[] = "set_rows_f16_iq4_nl_i64";

const uint64_t set_rows_f16_q1_0_i32_len = 39532;
const unsigned char set_rows_f16_q1_0_i32_data[] = "set_rows_f16_q1_0_i32";

const uint64_t set_rows_f16_q1_0_i64_len = 39552;
const unsigned char set_rows_f16_q1_0_i64_data[] = "set_rows_f16_q1_0_i64";

const uint64_t set_rows_f16_q2_0_i32_len = 37868;
const unsigned char set_rows_f16_q2_0_i32_data[] = "set_rows_f16_q2_0_i32";

const uint64_t set_rows_f16_q2_0_i64_len = 37888;
const unsigned char set_rows_f16_q2_0_i64_data[] = "set_rows_f16_q2_0_i64";

const uint64_t set_rows_f16_q4_0_i32_len = 16760;
const unsigned char set_rows_f16_q4_0_i32_data[] = "set_rows_f16_q4_0_i32";

const uint64_t set_rows_f16_q4_0_i64_len = 16780;
const unsigned char set_rows_f16_q4_0_i64_data[] = "set_rows_f16_q4_0_i64";

const uint64_t set_rows_f16_q4_1_i32_len = 17428;
const unsigned char set_rows_f16_q4_1_i32_data[] = "set_rows_f16_q4_1_i32";

const uint64_t set_rows_f16_q4_1_i64_len = 17448;
const unsigned char set_rows_f16_q4_1_i64_data[] = "set_rows_f16_q4_1_i64";

const uint64_t set_rows_f16_q5_0_i32_len = 20344;
const unsigned char set_rows_f16_q5_0_i32_data[] = "set_rows_f16_q5_0_i32";

const uint64_t set_rows_f16_q5_0_i64_len = 20364;
const unsigned char set_rows_f16_q5_0_i64_data[] = "set_rows_f16_q5_0_i64";

const uint64_t set_rows_f16_q5_1_i32_len = 19284;
const unsigned char set_rows_f16_q5_1_i32_data[] = "set_rows_f16_q5_1_i32";

const uint64_t set_rows_f16_q5_1_i64_len = 19304;
const unsigned char set_rows_f16_q5_1_i64_data[] = "set_rows_f16_q5_1_i64";

const uint64_t set_rows_f16_q8_0_i32_len = 14184;
const unsigned char set_rows_f16_q8_0_i32_data[] = "set_rows_f16_q8_0_i32";

const uint64_t set_rows_f16_q8_0_i64_len = 14204;
const unsigned char set_rows_f16_q8_0_i64_data[] = "set_rows_f16_q8_0_i64";

const uint64_t set_rows_f32_bf16_i32_len = 13628;
const unsigned char set_rows_f32_bf16_i32_data[] = "set_rows_f32_bf16_i32";

const uint64_t set_rows_f32_bf16_i64_len = 13648;
const unsigned char set_rows_f32_bf16_i64_data[] = "set_rows_f32_bf16_i64";

const uint64_t set_rows_f32_f16_i32_len = 5780;
const unsigned char set_rows_f32_f16_i32_data[] = "set_rows_f32_f16_i32";

const uint64_t set_rows_f32_f16_i64_len = 5800;
const unsigned char set_rows_f32_f16_i64_data[] = "set_rows_f32_f16_i64";

const uint64_t set_rows_f32_f32_i32_len = 5728;
const unsigned char set_rows_f32_f32_i32_data[] = "set_rows_f32_f32_i32";

const uint64_t set_rows_f32_f32_i64_len = 5748;
const unsigned char set_rows_f32_f32_i64_data[] = "set_rows_f32_f32_i64";

const uint64_t set_rows_f32_iq4_nl_i32_len = 14780;
const unsigned char set_rows_f32_iq4_nl_i32_data[] = "set_rows_f32_iq4_nl_i32";

const uint64_t set_rows_f32_iq4_nl_i64_len = 14800;
const unsigned char set_rows_f32_iq4_nl_i64_data[] = "set_rows_f32_iq4_nl_i64";

const uint64_t set_rows_f32_q1_0_i32_len = 37500;
const unsigned char set_rows_f32_q1_0_i32_data[] = "set_rows_f32_q1_0_i32";

const uint64_t set_rows_f32_q1_0_i64_len = 37520;
const unsigned char set_rows_f32_q1_0_i64_data[] = "set_rows_f32_q1_0_i64";

const uint64_t set_rows_f32_q2_0_i32_len = 36860;
const unsigned char set_rows_f32_q2_0_i32_data[] = "set_rows_f32_q2_0_i32";

const uint64_t set_rows_f32_q2_0_i64_len = 36880;
const unsigned char set_rows_f32_q2_0_i64_data[] = "set_rows_f32_q2_0_i64";

const uint64_t set_rows_f32_q4_0_i32_len = 16264;
const unsigned char set_rows_f32_q4_0_i32_data[] = "set_rows_f32_q4_0_i32";

const uint64_t set_rows_f32_q4_0_i64_len = 16284;
const unsigned char set_rows_f32_q4_0_i64_data[] = "set_rows_f32_q4_0_i64";

const uint64_t set_rows_f32_q4_1_i32_len = 16932;
const unsigned char set_rows_f32_q4_1_i32_data[] = "set_rows_f32_q4_1_i32";

const uint64_t set_rows_f32_q4_1_i64_len = 16952;
const unsigned char set_rows_f32_q4_1_i64_data[] = "set_rows_f32_q4_1_i64";

const uint64_t set_rows_f32_q5_0_i32_len = 19848;
const unsigned char set_rows_f32_q5_0_i32_data[] = "set_rows_f32_q5_0_i32";

const uint64_t set_rows_f32_q5_0_i64_len = 19868;
const unsigned char set_rows_f32_q5_0_i64_data[] = "set_rows_f32_q5_0_i64";

const uint64_t set_rows_f32_q5_1_i32_len = 18788;
const unsigned char set_rows_f32_q5_1_i32_data[] = "set_rows_f32_q5_1_i32";

const uint64_t set_rows_f32_q5_1_i64_len = 18808;
const unsigned char set_rows_f32_q5_1_i64_data[] = "set_rows_f32_q5_1_i64";

const uint64_t set_rows_f32_q8_0_i32_len = 13688;
const unsigned char set_rows_f32_q8_0_i32_data[] = "set_rows_f32_q8_0_i32";

const uint64_t set_rows_f32_q8_0_i64_len = 13708;
const unsigned char set_rows_f32_q8_0_i64_data[] = "set_rows_f32_q8_0_i64";


const uint64_t cpy_transpose_16_len = 10720;
const unsigned char cpy_transpose_16_data[] = "cpy_transpose_16";

const uint64_t cpy_transpose_32_len = 10568;
const unsigned char cpy_transpose_32_data[] = "cpy_transpose_32";


const uint64_t cpy_transpose_02_16_len = 10720;
const unsigned char cpy_transpose_02_16_data[] = "cpy_transpose_02_16";

const uint64_t cpy_transpose_02_32_len = 10568;
const unsigned char cpy_transpose_02_32_data[] = "cpy_transpose_02_32";


const uint64_t count_equal_i32_len = 1836;
const unsigned char count_equal_i32_data[] = "count_equal_i32";


const uint64_t count_experts_len = 5296;
const unsigned char count_experts_data[] = "count_experts";

const uint64_t count_experts_subgroup_len = 5972;
const unsigned char count_experts_subgroup_data[] = "count_experts_subgroup";


const uint64_t cross_entropy_loss_f32_len = 4240;
const unsigned char cross_entropy_loss_f32_data[] = "cross_entropy_loss_f32";


const uint64_t cross_entropy_loss_back_f32_len = 3960;
const unsigned char cross_entropy_loss_back_f32_data[] = "cross_entropy_loss_back_f32";


const uint64_t cumsum_f32_len = 5756;
const unsigned char cumsum_f32_data[] = "cumsum_f32";


const uint64_t cumsum_multipass1_f32_len = 4156;
const unsigned char cumsum_multipass1_f32_data[] = "cumsum_multipass1_f32";


const uint64_t cumsum_multipass2_f32_len = 3764;
const unsigned char cumsum_multipass2_f32_data[] = "cumsum_multipass2_f32";


const uint64_t dequant_f32_len = 3224;
const unsigned char dequant_f32_data[] = "dequant_f32";


const uint64_t dequant_iq1_m_len = 31144;
const unsigned char dequant_iq1_m_data[] = "dequant_iq1_m";


const uint64_t dequant_iq1_s_len = 29976;
const unsigned char dequant_iq1_s_data[] = "dequant_iq1_s";


const uint64_t dequant_iq2_s_len = 37552;
const unsigned char dequant_iq2_s_data[] = "dequant_iq2_s";


const uint64_t dequant_iq2_xs_len = 24832;
const unsigned char dequant_iq2_xs_data[] = "dequant_iq2_xs";


const uint64_t dequant_iq2_xxs_len = 18272;
const unsigned char dequant_iq2_xxs_data[] = "dequant_iq2_xxs";


const uint64_t dequant_iq3_s_len = 22596;
const unsigned char dequant_iq3_s_data[] = "dequant_iq3_s";


const uint64_t dequant_iq3_xxs_len = 16436;
const unsigned char dequant_iq3_xxs_data[] = "dequant_iq3_xxs";


const uint64_t dequant_iq4_nl_len = 6116;
const unsigned char dequant_iq4_nl_data[] = "dequant_iq4_nl";


const uint64_t dequant_iq4_xs_len = 10116;
const unsigned char dequant_iq4_xs_data[] = "dequant_iq4_xs";


const uint64_t dequant_mxfp4_len = 6560;
const unsigned char dequant_mxfp4_data[] = "dequant_mxfp4";


const uint64_t dequant_nvfp4_len = 7296;
const unsigned char dequant_nvfp4_data[] = "dequant_nvfp4";


const uint64_t dequant_q1_0_len = 3760;
const unsigned char dequant_q1_0_data[] = "dequant_q1_0";


const uint64_t dequant_q2_0_len = 2520;
const unsigned char dequant_q2_0_data[] = "dequant_q2_0";


const uint64_t dequant_q2_k_len = 3884;
const unsigned char dequant_q2_k_data[] = "dequant_q2_k";


const uint64_t dequant_q3_k_len = 4712;
const unsigned char dequant_q3_k_data[] = "dequant_q3_k";


const uint64_t dequant_q4_0_len = 5188;
const unsigned char dequant_q4_0_data[] = "dequant_q4_0";


const uint64_t dequant_q4_1_len = 5272;
const unsigned char dequant_q4_1_data[] = "dequant_q4_1";


const uint64_t dequant_q4_k_len = 5928;
const unsigned char dequant_q4_k_data[] = "dequant_q4_k";


const uint64_t dequant_q5_0_len = 6668;
const unsigned char dequant_q5_0_data[] = "dequant_q5_0";


const uint64_t dequant_q5_1_len = 6564;
const unsigned char dequant_q5_1_data[] = "dequant_q5_1";


const uint64_t dequant_q5_k_len = 5976;
const unsigned char dequant_q5_k_data[] = "dequant_q5_k";


const uint64_t dequant_q6_k_len = 4188;
const unsigned char dequant_q6_k_data[] = "dequant_q6_k";


const uint64_t dequant_q8_0_len = 4804;
const unsigned char dequant_q8_0_data[] = "dequant_q8_0";

const uint64_t dequant_q8_0_transpose_len = 5192;
const unsigned char dequant_q8_0_transpose_data[] = "dequant_q8_0_transpose";


const uint64_t dequant_tq1_0_len = 3240;
const unsigned char dequant_tq1_0_data[] = "dequant_tq1_0";


const uint64_t dequant_tq2_0_len = 2824;
const unsigned char dequant_tq2_0_data[] = "dequant_tq2_0";


const uint64_t diag_f16_len = 4268;
const unsigned char diag_f16_data[] = "diag_f16";

const uint64_t diag_f32_len = 4200;
const unsigned char diag_f32_data[] = "diag_f32";


const uint64_t diag_mask_inf_f32_len = 1528;
const unsigned char diag_mask_inf_f32_data[] = "diag_mask_inf_f32";


const uint64_t div_f16_f16_f16_len = 5984;
const unsigned char div_f16_f16_f16_data[] = "div_f16_f16_f16";

const uint64_t div_f16_f16_f32_len = 5984;
const unsigned char div_f16_f16_f32_data[] = "div_f16_f16_f32";

const uint64_t div_f16_f32_f16_len = 5984;
const unsigned char div_f16_f32_f16_data[] = "div_f16_f32_f16";

const uint64_t div_f16_f32_f32_len = 5968;
const unsigned char div_f16_f32_f32_data[] = "div_f16_f32_f32";

const uint64_t div_f32_len = 5916;
const unsigned char div_f32_data[] = "div_f32";

const uint64_t div_f32_f16_f16_len = 5984;
const unsigned char div_f32_f16_f16_data[] = "div_f32_f16_f16";

const uint64_t div_f32_f16_f32_len = 5968;
const unsigned char div_f32_f16_f32_data[] = "div_f32_f16_f32";

const uint64_t div_f32_f32_f16_len = 5968;
const unsigned char div_f32_f32_f16_data[] = "div_f32_f32_f16";

const uint64_t div_f32_f32_f32_len = 5916;
const unsigned char div_f32_f32_f32_data[] = "div_f32_f32_f32";

const void * div_data[2][2][2] = {{{div_f32_f32_f32_data,div_f32_f32_f16_data,}, {div_f32_f16_f32_data,div_f32_f16_f16_data,}, }, {{div_f16_f32_f32_data,div_f16_f32_f16_data,}, {div_f16_f16_f32_data,div_f16_f16_f16_data,}, }, };
const uint64_t div_len[2][2][2] = {{{div_f32_f32_f32_len,div_f32_f32_f16_len,}, {div_f32_f16_f32_len,div_f32_f16_f16_len,}, }, {{div_f16_f32_f32_len,div_f16_f32_f16_len,}, {div_f16_f16_f32_len,div_f16_f16_f16_len,}, }, };

const uint64_t dsv4_hc_comb_f32_len = 4248;
const unsigned char dsv4_hc_comb_f32_data[] = "dsv4_hc_comb_f32";


const uint64_t dsv4_hc_post_f32_len = 6076;
const unsigned char dsv4_hc_post_f32_data[] = "dsv4_hc_post_f32";


const uint64_t dsv4_hc_pre_f32_len = 4868;
const unsigned char dsv4_hc_pre_f32_data[] = "dsv4_hc_pre_f32";


const uint64_t fill_f16_len = 1304;
const unsigned char fill_f16_data[] = "fill_f16";

const uint64_t fill_f32_len = 1268;
const unsigned char fill_f32_data[] = "fill_f32";


const uint64_t flash_attn_f32_f16_len = 82340;
const unsigned char flash_attn_f32_f16_data[] = "flash_attn_f32_f16";

const uint64_t flash_attn_f32_f16_dot2_len = 97192;
const unsigned char flash_attn_f32_f16_dot2_data[] = "flash_attn_f32_f16_dot2";

const uint64_t flash_attn_f32_f16_dot2_f16acc_len = 97392;
const unsigned char flash_attn_f32_f16_dot2_f16acc_data[] = "flash_attn_f32_f16_dot2_f16acc";

const uint64_t flash_attn_f32_f16_f16acc_len = 82260;
const unsigned char flash_attn_f32_f16_f16acc_data[] = "flash_attn_f32_f16_f16acc";

const uint64_t flash_attn_f32_f16_f16acc_fp32_len = 82152;
const unsigned char flash_attn_f32_f16_f16acc_fp32_data[] = "flash_attn_f32_f16_f16acc_fp32";

const uint64_t flash_attn_f32_f16_f16acc_fp32_int8_len = 76052;
const unsigned char flash_attn_f32_f16_f16acc_fp32_int8_data[] = "flash_attn_f32_f16_f16acc_fp32_int8";

const uint64_t flash_attn_f32_f16_f16acc_int8_len = 76380;
const unsigned char flash_attn_f32_f16_f16acc_int8_data[] = "flash_attn_f32_f16_f16acc_int8";

const uint64_t flash_attn_f32_f16_fp32_len = 82152;
const unsigned char flash_attn_f32_f16_fp32_data[] = "flash_attn_f32_f16_fp32";

const uint64_t flash_attn_f32_f16_fp32_int8_len = 76052;
const unsigned char flash_attn_f32_f16_fp32_int8_data[] = "flash_attn_f32_f16_fp32_int8";

const uint64_t flash_attn_f32_f16_int8_len = 76316;
const unsigned char flash_attn_f32_f16_int8_data[] = "flash_attn_f32_f16_int8";


const uint64_t flash_attn_f32_f16_bf16_cm1_len = 70596;
const unsigned char flash_attn_f32_f16_bf16_cm1_data[] = "flash_attn_f32_f16_bf16_cm1";

const uint64_t flash_attn_f32_f16_cm1_len = 100932;
const unsigned char flash_attn_f32_f16_cm1_data[] = "flash_attn_f32_f16_cm1";

const uint64_t flash_attn_f32_f16_f16acc_cm1_len = 101020;
const unsigned char flash_attn_f32_f16_f16acc_cm1_data[] = "flash_attn_f32_f16_f16acc_cm1";


const uint64_t flash_attn_f32_f16_bf16_cm2_len = 39688;
const unsigned char flash_attn_f32_f16_bf16_cm2_data[] = "flash_attn_f32_f16_bf16_cm2";

const uint64_t flash_attn_f32_f16_cm2_len = 64028;
const unsigned char flash_attn_f32_f16_cm2_data[] = "flash_attn_f32_f16_cm2";

const uint64_t flash_attn_f32_f16_f16acc_cm2_len = 64436;
const unsigned char flash_attn_f32_f16_f16acc_cm2_data[] = "flash_attn_f32_f16_f16acc_cm2";


const uint64_t fa_decode_ph1_cm1_len = 25836;
const unsigned char fa_decode_ph1_cm1_data[] = "fa_decode_ph1_cm1";


const uint64_t fa_decode_ph2_cm1_len = 52480;
const unsigned char fa_decode_ph2_cm1_data[] = "fa_decode_ph2_cm1";


const uint64_t fa_mask_opt_len = 12380;
const unsigned char fa_mask_opt_data[] = "fa_mask_opt";


const uint64_t fa_sparse_compact_len = 3980;
const unsigned char fa_sparse_compact_data[] = "fa_sparse_compact";

const uint64_t fa_sparse_compact_subgroup_len = 4784;
const unsigned char fa_sparse_compact_subgroup_data[] = "fa_sparse_compact_subgroup";


const uint64_t fa_split_k_reduce_len = 5412;
const unsigned char fa_split_k_reduce_data[] = "fa_split_k_reduce";


const uint64_t fwht_f32_len = 3908;
const unsigned char fwht_f32_data[] = "fwht_f32";

const uint64_t fwht_shmem_f32_len = 4392;
const unsigned char fwht_shmem_f32_data[] = "fwht_shmem_f32";


const uint64_t gated_delta_net_f32_len = 8948;
const unsigned char gated_delta_net_f32_data[] = "gated_delta_net_f32";

const uint64_t gated_delta_net_f32_nocluster_len = 8140;
const unsigned char gated_delta_net_f32_nocluster_data[] = "gated_delta_net_f32_nocluster";

const uint64_t gated_delta_net_f32_shmem_len = 8888;
const unsigned char gated_delta_net_f32_shmem_data[] = "gated_delta_net_f32_shmem";


const uint64_t geglu_f16_len = 5996;
const unsigned char geglu_f16_data[] = "geglu_f16";

const uint64_t geglu_f32_len = 5832;
const unsigned char geglu_f32_data[] = "geglu_f32";


const uint64_t geglu_erf_f16_len = 6792;
const unsigned char geglu_erf_f16_data[] = "geglu_erf_f16";

const uint64_t geglu_erf_f32_len = 6628;
const unsigned char geglu_erf_f32_data[] = "geglu_erf_f32";


const uint64_t geglu_quick_f16_len = 5528;
const unsigned char geglu_quick_f16_data[] = "geglu_quick_f16";

const uint64_t geglu_quick_f32_len = 5364;
const unsigned char geglu_quick_f32_data[] = "geglu_quick_f32";


const uint64_t get_rows_bf16_len = 6768;
const unsigned char get_rows_bf16_data[] = "get_rows_bf16";

const uint64_t get_rows_bf16_f32_len = 6740;
const unsigned char get_rows_bf16_f32_data[] = "get_rows_bf16_f32";

const uint64_t get_rows_f16_len = 3840;
const unsigned char get_rows_f16_data[] = "get_rows_f16";

const uint64_t get_rows_f16_f32_len = 3840;
const unsigned char get_rows_f16_f32_data[] = "get_rows_f16_f32";

const uint64_t get_rows_f32_len = 3840;
const unsigned char get_rows_f32_data[] = "get_rows_f32";

const uint64_t get_rows_f32_f32_len = 3788;
const unsigned char get_rows_f32_f32_data[] = "get_rows_f32_f32";

const uint64_t get_rows_i32_len = 3788;
const unsigned char get_rows_i32_data[] = "get_rows_i32";


const uint64_t get_rows_back_f32_len = 3428;
const unsigned char get_rows_back_f32_data[] = "get_rows_back_f32";


const uint64_t get_rows_iq1_m_len = 27168;
const unsigned char get_rows_iq1_m_data[] = "get_rows_iq1_m";

const uint64_t get_rows_iq1_m_f32_len = 27124;
const unsigned char get_rows_iq1_m_f32_data[] = "get_rows_iq1_m_f32";

const uint64_t get_rows_iq1_s_len = 26428;
const unsigned char get_rows_iq1_s_data[] = "get_rows_iq1_s";

const uint64_t get_rows_iq1_s_f32_len = 26412;
const unsigned char get_rows_iq1_s_f32_data[] = "get_rows_iq1_s_f32";

const uint64_t get_rows_iq2_s_len = 32032;
const unsigned char get_rows_iq2_s_data[] = "get_rows_iq2_s";

const uint64_t get_rows_iq2_s_f32_len = 32016;
const unsigned char get_rows_iq2_s_f32_data[] = "get_rows_iq2_s_f32";

const uint64_t get_rows_iq2_xs_len = 19356;
const unsigned char get_rows_iq2_xs_data[] = "get_rows_iq2_xs";

const uint64_t get_rows_iq2_xs_f32_len = 19340;
const unsigned char get_rows_iq2_xs_f32_data[] = "get_rows_iq2_xs_f32";

const uint64_t get_rows_iq2_xxs_len = 13492;
const unsigned char get_rows_iq2_xxs_data[] = "get_rows_iq2_xxs";

const uint64_t get_rows_iq2_xxs_f32_len = 13476;
const unsigned char get_rows_iq2_xxs_f32_data[] = "get_rows_iq2_xxs_f32";

const uint64_t get_rows_iq3_s_len = 16160;
const unsigned char get_rows_iq3_s_data[] = "get_rows_iq3_s";

const uint64_t get_rows_iq3_s_f32_len = 16144;
const unsigned char get_rows_iq3_s_f32_data[] = "get_rows_iq3_s_f32";

const uint64_t get_rows_iq3_xxs_len = 11244;
const unsigned char get_rows_iq3_xxs_data[] = "get_rows_iq3_xxs";

const uint64_t get_rows_iq3_xxs_f32_len = 11228;
const unsigned char get_rows_iq3_xxs_f32_data[] = "get_rows_iq3_xxs_f32";

const uint64_t get_rows_iq4_nl_len = 5324;
const unsigned char get_rows_iq4_nl_data[] = "get_rows_iq4_nl";

const uint64_t get_rows_iq4_nl_f32_len = 5308;
const unsigned char get_rows_iq4_nl_f32_data[] = "get_rows_iq4_nl_f32";

const uint64_t get_rows_iq4_xs_len = 6316;
const unsigned char get_rows_iq4_xs_data[] = "get_rows_iq4_xs";

const uint64_t get_rows_iq4_xs_f32_len = 6300;
const unsigned char get_rows_iq4_xs_f32_data[] = "get_rows_iq4_xs_f32";

const uint64_t get_rows_mxfp4_len = 5544;
const unsigned char get_rows_mxfp4_data[] = "get_rows_mxfp4";

const uint64_t get_rows_mxfp4_f32_len = 5492;
const unsigned char get_rows_mxfp4_f32_data[] = "get_rows_mxfp4_f32";

const uint64_t get_rows_nvfp4_len = 6568;
const unsigned char get_rows_nvfp4_data[] = "get_rows_nvfp4";

const uint64_t get_rows_nvfp4_f32_len = 6524;
const unsigned char get_rows_nvfp4_f32_data[] = "get_rows_nvfp4_f32";

const uint64_t get_rows_q1_0_len = 4572;
const unsigned char get_rows_q1_0_data[] = "get_rows_q1_0";

const uint64_t get_rows_q1_0_f32_len = 4556;
const unsigned char get_rows_q1_0_f32_data[] = "get_rows_q1_0_f32";

const uint64_t get_rows_q2_0_len = 4596;
const unsigned char get_rows_q2_0_data[] = "get_rows_q2_0";

const uint64_t get_rows_q2_0_f32_len = 4580;
const unsigned char get_rows_q2_0_f32_data[] = "get_rows_q2_0_f32";

const uint64_t get_rows_q2_k_len = 5224;
const unsigned char get_rows_q2_k_data[] = "get_rows_q2_k";

const uint64_t get_rows_q2_k_f32_len = 5192;
const unsigned char get_rows_q2_k_f32_data[] = "get_rows_q2_k_f32";

const uint64_t get_rows_q3_k_len = 6096;
const unsigned char get_rows_q3_k_data[] = "get_rows_q3_k";

const uint64_t get_rows_q3_k_f32_len = 6080;
const unsigned char get_rows_q3_k_f32_data[] = "get_rows_q3_k_f32";

const uint64_t get_rows_q4_0_len = 4516;
const unsigned char get_rows_q4_0_data[] = "get_rows_q4_0";

const uint64_t get_rows_q4_0_f32_len = 4500;
const unsigned char get_rows_q4_0_f32_data[] = "get_rows_q4_0_f32";

const uint64_t get_rows_q4_1_len = 4884;
const unsigned char get_rows_q4_1_data[] = "get_rows_q4_1";

const uint64_t get_rows_q4_1_f32_len = 4852;
const unsigned char get_rows_q4_1_f32_data[] = "get_rows_q4_1_f32";

const uint64_t get_rows_q4_k_len = 6204;
const unsigned char get_rows_q4_k_data[] = "get_rows_q4_k";

const uint64_t get_rows_q4_k_f32_len = 6172;
const unsigned char get_rows_q4_k_f32_data[] = "get_rows_q4_k_f32";

const uint64_t get_rows_q5_0_len = 4964;
const unsigned char get_rows_q5_0_data[] = "get_rows_q5_0";

const uint64_t get_rows_q5_0_f32_len = 4948;
const unsigned char get_rows_q5_0_f32_data[] = "get_rows_q5_0_f32";

const uint64_t get_rows_q5_1_len = 5184;
const unsigned char get_rows_q5_1_data[] = "get_rows_q5_1";

const uint64_t get_rows_q5_1_f32_len = 5152;
const unsigned char get_rows_q5_1_f32_data[] = "get_rows_q5_1_f32";

const uint64_t get_rows_q5_k_len = 6744;
const unsigned char get_rows_q5_k_data[] = "get_rows_q5_k";

const uint64_t get_rows_q5_k_f32_len = 6712;
const unsigned char get_rows_q5_k_f32_data[] = "get_rows_q5_k_f32";

const uint64_t get_rows_q6_k_len = 5824;
const unsigned char get_rows_q6_k_data[] = "get_rows_q6_k";

const uint64_t get_rows_q6_k_f32_len = 5808;
const unsigned char get_rows_q6_k_f32_data[] = "get_rows_q6_k_f32";

const uint64_t get_rows_q8_0_len = 4436;
const unsigned char get_rows_q8_0_data[] = "get_rows_q8_0";

const uint64_t get_rows_q8_0_f32_len = 4420;
const unsigned char get_rows_q8_0_f32_data[] = "get_rows_q8_0_f32";

const uint64_t get_rows_tq1_0_len = 6836;
const unsigned char get_rows_tq1_0_data[] = "get_rows_tq1_0";

const uint64_t get_rows_tq1_0_f32_len = 6820;
const unsigned char get_rows_tq1_0_f32_data[] = "get_rows_tq1_0_f32";

const uint64_t get_rows_tq2_0_len = 4776;
const unsigned char get_rows_tq2_0_data[] = "get_rows_tq2_0";

const uint64_t get_rows_tq2_0_f32_len = 4760;
const unsigned char get_rows_tq2_0_f32_data[] = "get_rows_tq2_0_f32";


const uint64_t gated_linear_attn_f32_len = 28520;
const unsigned char gated_linear_attn_f32_data[] = "gated_linear_attn_f32";


const uint64_t group_norm_f32_len = 3128;
const unsigned char group_norm_f32_data[] = "group_norm_f32";


const uint64_t im2col_f32_len = 5164;
const unsigned char im2col_f32_data[] = "im2col_f32";

const uint64_t im2col_f32_bda_len = 5424;
const unsigned char im2col_f32_bda_data[] = "im2col_f32_bda";

const uint64_t im2col_f32_f16_len = 5216;
const unsigned char im2col_f32_f16_data[] = "im2col_f32_f16";

const uint64_t im2col_f32_f16_bda_len = 5444;
const unsigned char im2col_f32_f16_bda_data[] = "im2col_f32_f16_bda";


const uint64_t im2col_3d_f32_len = 4872;
const unsigned char im2col_3d_f32_data[] = "im2col_3d_f32";

const uint64_t im2col_3d_f32_bda_len = 5004;
const unsigned char im2col_3d_f32_bda_data[] = "im2col_3d_f32_bda";

const uint64_t im2col_3d_f32_f16_len = 4940;
const unsigned char im2col_3d_f32_f16_data[] = "im2col_3d_f32_f16";

const uint64_t im2col_3d_f32_f16_bda_len = 5056;
const unsigned char im2col_3d_f32_f16_bda_data[] = "im2col_3d_f32_f16_bda";


const uint64_t l2_norm_f32_len = 5880;
const unsigned char l2_norm_f32_data[] = "l2_norm_f32";


const uint64_t lightning_indexer_f32_len = 25532;
const unsigned char lightning_indexer_f32_data[] = "lightning_indexer_f32";


const uint64_t log_f16_len = 4752;
const unsigned char log_f16_data[] = "log_f16";

const uint64_t log_f32_len = 4700;
const unsigned char log_f32_data[] = "log_f32";


const uint64_t mul_f16_f16_f16_len = 5984;
const unsigned char mul_f16_f16_f16_data[] = "mul_f16_f16_f16";

const uint64_t mul_f16_f16_f32_len = 5984;
const unsigned char mul_f16_f16_f32_data[] = "mul_f16_f16_f32";

const uint64_t mul_f16_f32_f16_len = 5984;
const unsigned char mul_f16_f32_f16_data[] = "mul_f16_f32_f16";

const uint64_t mul_f16_f32_f32_len = 5968;
const unsigned char mul_f16_f32_f32_data[] = "mul_f16_f32_f32";

const uint64_t mul_f32_len = 5916;
const unsigned char mul_f32_data[] = "mul_f32";

const uint64_t mul_f32_f16_f16_len = 5984;
const unsigned char mul_f32_f16_f16_data[] = "mul_f32_f16_f16";

const uint64_t mul_f32_f16_f32_len = 5968;
const unsigned char mul_f32_f16_f32_data[] = "mul_f32_f16_f32";

const uint64_t mul_f32_f32_f16_len = 5968;
const unsigned char mul_f32_f32_f16_data[] = "mul_f32_f32_f16";

const uint64_t mul_f32_f32_f32_len = 5916;
const unsigned char mul_f32_f32_f32_data[] = "mul_f32_f32_f32";

const void * mul_data[2][2][2] = {{{mul_f32_f32_f32_data,mul_f32_f32_f16_data,}, {mul_f32_f16_f32_data,mul_f32_f16_f16_data,}, }, {{mul_f16_f32_f32_data,mul_f16_f32_f16_data,}, {mul_f16_f16_f32_data,mul_f16_f16_f16_data,}, }, };
const uint64_t mul_len[2][2][2] = {{{mul_f32_f32_f32_len,mul_f32_f32_f16_len,}, {mul_f32_f16_f32_len,mul_f32_f16_f16_len,}, }, {{mul_f16_f32_f32_len,mul_f16_f32_f16_len,}, {mul_f16_f16_f32_len,mul_f16_f16_f16_len,}, }, };

const uint64_t split_k_reduce_len = 2764;
const unsigned char split_k_reduce_data[] = "split_k_reduce";


const uint64_t mul_mat_vec_bf16_f16_f32_len = 29984;
const unsigned char mul_mat_vec_bf16_f16_f32_data[] = "mul_mat_vec_bf16_f16_f32";

const uint64_t mul_mat_vec_bf16_f16_f32_subgroup_len = 30464;
const unsigned char mul_mat_vec_bf16_f16_f32_subgroup_data[] = "mul_mat_vec_bf16_f16_f32_subgroup";

const uint64_t mul_mat_vec_bf16_f16_f32_subgroup_no_shmem_len = 28896;
const unsigned char mul_mat_vec_bf16_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_bf16_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_bf16_f32_f32_len = 29748;
const unsigned char mul_mat_vec_bf16_f32_f32_data[] = "mul_mat_vec_bf16_f32_f32";

const uint64_t mul_mat_vec_bf16_f32_f32_subgroup_len = 30228;
const unsigned char mul_mat_vec_bf16_f32_f32_subgroup_data[] = "mul_mat_vec_bf16_f32_f32_subgroup";

const uint64_t mul_mat_vec_bf16_f32_f32_subgroup_no_shmem_len = 28660;
const unsigned char mul_mat_vec_bf16_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_bf16_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_f16_f16_f32_len = 34732;
const unsigned char mul_mat_vec_f16_f16_f32_data[] = "mul_mat_vec_f16_f16_f32";

const uint64_t mul_mat_vec_f16_f16_f32_subgroup_len = 34860;
const unsigned char mul_mat_vec_f16_f16_f32_subgroup_data[] = "mul_mat_vec_f16_f16_f32_subgroup";

const uint64_t mul_mat_vec_f16_f16_f32_subgroup_no_shmem_len = 33240;
const unsigned char mul_mat_vec_f16_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_f16_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_f16_f32_f32_len = 34044;
const unsigned char mul_mat_vec_f16_f32_f32_data[] = "mul_mat_vec_f16_f32_f32";

const uint64_t mul_mat_vec_f16_f32_f32_subgroup_len = 34172;
const unsigned char mul_mat_vec_f16_f32_f32_subgroup_data[] = "mul_mat_vec_f16_f32_f32_subgroup";

const uint64_t mul_mat_vec_f16_f32_f32_subgroup_no_shmem_len = 32552;
const unsigned char mul_mat_vec_f16_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_f16_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_f32_f16_f32_len = 33948;
const unsigned char mul_mat_vec_f32_f16_f32_data[] = "mul_mat_vec_f32_f16_f32";

const uint64_t mul_mat_vec_f32_f16_f32_subgroup_len = 34076;
const unsigned char mul_mat_vec_f32_f16_f32_subgroup_data[] = "mul_mat_vec_f32_f16_f32_subgroup";

const uint64_t mul_mat_vec_f32_f16_f32_subgroup_no_shmem_len = 32456;
const unsigned char mul_mat_vec_f32_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_f32_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_f32_f32_f32_len = 33224;
const unsigned char mul_mat_vec_f32_f32_f32_data[] = "mul_mat_vec_f32_f32_f32";

const uint64_t mul_mat_vec_f32_f32_f32_subgroup_len = 33352;
const unsigned char mul_mat_vec_f32_f32_f32_subgroup_data[] = "mul_mat_vec_f32_f32_f32_subgroup";

const uint64_t mul_mat_vec_f32_f32_f32_subgroup_no_shmem_len = 31732;
const unsigned char mul_mat_vec_f32_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_f32_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_bf16_f32_f32_len = 30064;
const unsigned char mul_mat_vec_id_bf16_f32_f32_data[] = "mul_mat_vec_id_bf16_f32_f32";

const uint64_t mul_mat_vec_id_bf16_f32_f32_subgroup_len = 30536;
const unsigned char mul_mat_vec_id_bf16_f32_f32_subgroup_data[] = "mul_mat_vec_id_bf16_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_bf16_f32_f32_subgroup_no_shmem_len = 28968;
const unsigned char mul_mat_vec_id_bf16_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_bf16_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_f16_f32_f32_len = 34440;
const unsigned char mul_mat_vec_id_f16_f32_f32_data[] = "mul_mat_vec_id_f16_f32_f32";

const uint64_t mul_mat_vec_id_f16_f32_f32_subgroup_len = 34512;
const unsigned char mul_mat_vec_id_f16_f32_f32_subgroup_data[] = "mul_mat_vec_id_f16_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_f16_f32_f32_subgroup_no_shmem_len = 32940;
const unsigned char mul_mat_vec_id_f16_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_f16_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_f32_f32_f32_len = 33620;
const unsigned char mul_mat_vec_id_f32_f32_f32_data[] = "mul_mat_vec_id_f32_f32_f32";

const uint64_t mul_mat_vec_id_f32_f32_f32_subgroup_len = 33692;
const unsigned char mul_mat_vec_id_f32_f32_f32_subgroup_data[] = "mul_mat_vec_id_f32_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_f32_f32_f32_subgroup_no_shmem_len = 32120;
const unsigned char mul_mat_vec_id_f32_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_f32_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_iq4_nl_f32_f32_len = 25628;
const unsigned char mul_mat_vec_id_iq4_nl_f32_f32_data[] = "mul_mat_vec_id_iq4_nl_f32_f32";

const uint64_t mul_mat_vec_id_iq4_nl_f32_f32_subgroup_len = 25716;
const unsigned char mul_mat_vec_id_iq4_nl_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq4_nl_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq4_nl_f32_f32_subgroup_no_shmem_len = 24176;
const unsigned char mul_mat_vec_id_iq4_nl_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq4_nl_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_len = 29416;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_data[] = "mul_mat_vec_id_mxfp4_f32_f32";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_ocp_len = 37932;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_ocp_data[] = "mul_mat_vec_id_mxfp4_f32_f32_ocp";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_len = 38004;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_data[] = "mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_no_shmem_len = 36192;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_subgroup_len = 29488;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_subgroup_data[] = "mul_mat_vec_id_mxfp4_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_mxfp4_f32_f32_subgroup_no_shmem_len = 27932;
const unsigned char mul_mat_vec_id_mxfp4_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_mxfp4_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_len = 35888;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_data[] = "mul_mat_vec_id_nvfp4_f32_f32";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_ocp_len = 40764;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_ocp_data[] = "mul_mat_vec_id_nvfp4_f32_f32_ocp";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_len = 40852;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_data[] = "mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_no_shmem_len = 39040;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_subgroup_len = 35976;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_subgroup_data[] = "mul_mat_vec_id_nvfp4_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_nvfp4_f32_f32_subgroup_no_shmem_len = 34436;
const unsigned char mul_mat_vec_id_nvfp4_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_nvfp4_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q1_0_f32_f32_len = 23376;
const unsigned char mul_mat_vec_id_q1_0_f32_f32_data[] = "mul_mat_vec_id_q1_0_f32_f32";

const uint64_t mul_mat_vec_id_q1_0_f32_f32_subgroup_len = 23464;
const unsigned char mul_mat_vec_id_q1_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_q1_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q1_0_f32_f32_subgroup_no_shmem_len = 21892;
const unsigned char mul_mat_vec_id_q1_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q1_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q2_0_f32_f32_len = 22316;
const unsigned char mul_mat_vec_id_q2_0_f32_f32_data[] = "mul_mat_vec_id_q2_0_f32_f32";

const uint64_t mul_mat_vec_id_q2_0_f32_f32_subgroup_len = 22388;
const unsigned char mul_mat_vec_id_q2_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_q2_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q2_0_f32_f32_subgroup_no_shmem_len = 20816;
const unsigned char mul_mat_vec_id_q2_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q2_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q4_0_f32_f32_len = 24140;
const unsigned char mul_mat_vec_id_q4_0_f32_f32_data[] = "mul_mat_vec_id_q4_0_f32_f32";

const uint64_t mul_mat_vec_id_q4_0_f32_f32_subgroup_len = 24228;
const unsigned char mul_mat_vec_id_q4_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_q4_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_0_f32_f32_subgroup_no_shmem_len = 22656;
const unsigned char mul_mat_vec_id_q4_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q4_1_f32_f32_len = 26368;
const unsigned char mul_mat_vec_id_q4_1_f32_f32_data[] = "mul_mat_vec_id_q4_1_f32_f32";

const uint64_t mul_mat_vec_id_q4_1_f32_f32_subgroup_len = 26456;
const unsigned char mul_mat_vec_id_q4_1_f32_f32_subgroup_data[] = "mul_mat_vec_id_q4_1_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_1_f32_f32_subgroup_no_shmem_len = 24884;
const unsigned char mul_mat_vec_id_q4_1_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_1_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q5_0_f32_f32_len = 29420;
const unsigned char mul_mat_vec_id_q5_0_f32_f32_data[] = "mul_mat_vec_id_q5_0_f32_f32";

const uint64_t mul_mat_vec_id_q5_0_f32_f32_subgroup_len = 29492;
const unsigned char mul_mat_vec_id_q5_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_q5_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_0_f32_f32_subgroup_no_shmem_len = 27920;
const unsigned char mul_mat_vec_id_q5_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q5_1_f32_f32_len = 30840;
const unsigned char mul_mat_vec_id_q5_1_f32_f32_data[] = "mul_mat_vec_id_q5_1_f32_f32";

const uint64_t mul_mat_vec_id_q5_1_f32_f32_subgroup_len = 30912;
const unsigned char mul_mat_vec_id_q5_1_f32_f32_subgroup_data[] = "mul_mat_vec_id_q5_1_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_1_f32_f32_subgroup_no_shmem_len = 29340;
const unsigned char mul_mat_vec_id_q5_1_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_1_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q8_0_f32_f32_len = 23208;
const unsigned char mul_mat_vec_id_q8_0_f32_f32_data[] = "mul_mat_vec_id_q8_0_f32_f32";

const uint64_t mul_mat_vec_id_q8_0_f32_f32_subgroup_len = 23296;
const unsigned char mul_mat_vec_id_q8_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_q8_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q8_0_f32_f32_subgroup_no_shmem_len = 21724;
const unsigned char mul_mat_vec_id_q8_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q8_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq4_nl_f16_f32_len = 25424;
const unsigned char mul_mat_vec_iq4_nl_f16_f32_data[] = "mul_mat_vec_iq4_nl_f16_f32";

const uint64_t mul_mat_vec_iq4_nl_f16_f32_subgroup_len = 25568;
const unsigned char mul_mat_vec_iq4_nl_f16_f32_subgroup_data[] = "mul_mat_vec_iq4_nl_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq4_nl_f16_f32_subgroup_no_shmem_len = 23980;
const unsigned char mul_mat_vec_iq4_nl_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq4_nl_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq4_nl_f32_f32_len = 25216;
const unsigned char mul_mat_vec_iq4_nl_f32_f32_data[] = "mul_mat_vec_iq4_nl_f32_f32";

const uint64_t mul_mat_vec_iq4_nl_f32_f32_subgroup_len = 25360;
const unsigned char mul_mat_vec_iq4_nl_f32_f32_subgroup_data[] = "mul_mat_vec_iq4_nl_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq4_nl_f32_f32_subgroup_no_shmem_len = 23772;
const unsigned char mul_mat_vec_iq4_nl_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq4_nl_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_mxfp4_f16_f32_len = 29264;
const unsigned char mul_mat_vec_mxfp4_f16_f32_data[] = "mul_mat_vec_mxfp4_f16_f32";

const uint64_t mul_mat_vec_mxfp4_f16_f32_ocp_len = 37948;
const unsigned char mul_mat_vec_mxfp4_f16_f32_ocp_data[] = "mul_mat_vec_mxfp4_f16_f32_ocp";

const uint64_t mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_len = 38076;
const unsigned char mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_data[] = "mul_mat_vec_mxfp4_f16_f32_ocp_subgroup";

const uint64_t mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_no_shmem_len = 36216;
const unsigned char mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_mxfp4_f16_f32_subgroup_len = 29392;
const unsigned char mul_mat_vec_mxfp4_f16_f32_subgroup_data[] = "mul_mat_vec_mxfp4_f16_f32_subgroup";

const uint64_t mul_mat_vec_mxfp4_f16_f32_subgroup_no_shmem_len = 27788;
const unsigned char mul_mat_vec_mxfp4_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_mxfp4_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_mxfp4_f32_f32_len = 29036;
const unsigned char mul_mat_vec_mxfp4_f32_f32_data[] = "mul_mat_vec_mxfp4_f32_f32";

const uint64_t mul_mat_vec_mxfp4_f32_f32_ocp_len = 37704;
const unsigned char mul_mat_vec_mxfp4_f32_f32_ocp_data[] = "mul_mat_vec_mxfp4_f32_f32_ocp";

const uint64_t mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_len = 37832;
const unsigned char mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_data[] = "mul_mat_vec_mxfp4_f32_f32_ocp_subgroup";

const uint64_t mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_no_shmem_len = 35972;
const unsigned char mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_mxfp4_f32_f32_subgroup_len = 29164;
const unsigned char mul_mat_vec_mxfp4_f32_f32_subgroup_data[] = "mul_mat_vec_mxfp4_f32_f32_subgroup";

const uint64_t mul_mat_vec_mxfp4_f32_f32_subgroup_no_shmem_len = 27560;
const unsigned char mul_mat_vec_mxfp4_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_mxfp4_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_nvfp4_f16_f32_len = 35728;
const unsigned char mul_mat_vec_nvfp4_f16_f32_data[] = "mul_mat_vec_nvfp4_f16_f32";

const uint64_t mul_mat_vec_nvfp4_f16_f32_ocp_len = 40788;
const unsigned char mul_mat_vec_nvfp4_f16_f32_ocp_data[] = "mul_mat_vec_nvfp4_f16_f32_ocp";

const uint64_t mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_len = 40932;
const unsigned char mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_data[] = "mul_mat_vec_nvfp4_f16_f32_ocp_subgroup";

const uint64_t mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_no_shmem_len = 39072;
const unsigned char mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_nvfp4_f16_f32_subgroup_len = 35872;
const unsigned char mul_mat_vec_nvfp4_f16_f32_subgroup_data[] = "mul_mat_vec_nvfp4_f16_f32_subgroup";

const uint64_t mul_mat_vec_nvfp4_f16_f32_subgroup_no_shmem_len = 34284;
const unsigned char mul_mat_vec_nvfp4_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_nvfp4_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_nvfp4_f32_f32_len = 35508;
const unsigned char mul_mat_vec_nvfp4_f32_f32_data[] = "mul_mat_vec_nvfp4_f32_f32";

const uint64_t mul_mat_vec_nvfp4_f32_f32_ocp_len = 40552;
const unsigned char mul_mat_vec_nvfp4_f32_f32_ocp_data[] = "mul_mat_vec_nvfp4_f32_f32_ocp";

const uint64_t mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_len = 40696;
const unsigned char mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_data[] = "mul_mat_vec_nvfp4_f32_f32_ocp_subgroup";

const uint64_t mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_no_shmem_len = 38836;
const unsigned char mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_no_shmem_data[] = "mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_no_shmem";

const uint64_t mul_mat_vec_nvfp4_f32_f32_subgroup_len = 35652;
const unsigned char mul_mat_vec_nvfp4_f32_f32_subgroup_data[] = "mul_mat_vec_nvfp4_f32_f32_subgroup";

const uint64_t mul_mat_vec_nvfp4_f32_f32_subgroup_no_shmem_len = 34064;
const unsigned char mul_mat_vec_nvfp4_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_nvfp4_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q1_0_f16_f32_len = 23204;
const unsigned char mul_mat_vec_q1_0_f16_f32_data[] = "mul_mat_vec_q1_0_f16_f32";

const uint64_t mul_mat_vec_q1_0_f16_f32_subgroup_len = 23348;
const unsigned char mul_mat_vec_q1_0_f16_f32_subgroup_data[] = "mul_mat_vec_q1_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_q1_0_f16_f32_subgroup_no_shmem_len = 21728;
const unsigned char mul_mat_vec_q1_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q1_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q1_0_f32_f32_len = 22996;
const unsigned char mul_mat_vec_q1_0_f32_f32_data[] = "mul_mat_vec_q1_0_f32_f32";

const uint64_t mul_mat_vec_q1_0_f32_f32_subgroup_len = 23140;
const unsigned char mul_mat_vec_q1_0_f32_f32_subgroup_data[] = "mul_mat_vec_q1_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_q1_0_f32_f32_subgroup_no_shmem_len = 21520;
const unsigned char mul_mat_vec_q1_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q1_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_0_f16_f32_len = 22144;
const unsigned char mul_mat_vec_q2_0_f16_f32_data[] = "mul_mat_vec_q2_0_f16_f32";

const uint64_t mul_mat_vec_q2_0_f16_f32_subgroup_len = 22272;
const unsigned char mul_mat_vec_q2_0_f16_f32_subgroup_data[] = "mul_mat_vec_q2_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_q2_0_f16_f32_subgroup_no_shmem_len = 20652;
const unsigned char mul_mat_vec_q2_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_0_f32_f32_len = 21936;
const unsigned char mul_mat_vec_q2_0_f32_f32_data[] = "mul_mat_vec_q2_0_f32_f32";

const uint64_t mul_mat_vec_q2_0_f32_f32_subgroup_len = 22064;
const unsigned char mul_mat_vec_q2_0_f32_f32_subgroup_data[] = "mul_mat_vec_q2_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_q2_0_f32_f32_subgroup_no_shmem_len = 20444;
const unsigned char mul_mat_vec_q2_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_0_f16_f32_len = 23936;
const unsigned char mul_mat_vec_q4_0_f16_f32_data[] = "mul_mat_vec_q4_0_f16_f32";

const uint64_t mul_mat_vec_q4_0_f16_f32_subgroup_len = 24080;
const unsigned char mul_mat_vec_q4_0_f16_f32_subgroup_data[] = "mul_mat_vec_q4_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_q4_0_f16_f32_subgroup_no_shmem_len = 22460;
const unsigned char mul_mat_vec_q4_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_0_f32_f32_len = 23728;
const unsigned char mul_mat_vec_q4_0_f32_f32_data[] = "mul_mat_vec_q4_0_f32_f32";

const uint64_t mul_mat_vec_q4_0_f32_f32_subgroup_len = 23872;
const unsigned char mul_mat_vec_q4_0_f32_f32_subgroup_data[] = "mul_mat_vec_q4_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_q4_0_f32_f32_subgroup_no_shmem_len = 22252;
const unsigned char mul_mat_vec_q4_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_1_f16_f32_len = 26180;
const unsigned char mul_mat_vec_q4_1_f16_f32_data[] = "mul_mat_vec_q4_1_f16_f32";

const uint64_t mul_mat_vec_q4_1_f16_f32_subgroup_len = 26324;
const unsigned char mul_mat_vec_q4_1_f16_f32_subgroup_data[] = "mul_mat_vec_q4_1_f16_f32_subgroup";

const uint64_t mul_mat_vec_q4_1_f16_f32_subgroup_no_shmem_len = 24704;
const unsigned char mul_mat_vec_q4_1_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_1_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_1_f32_f32_len = 25972;
const unsigned char mul_mat_vec_q4_1_f32_f32_data[] = "mul_mat_vec_q4_1_f32_f32";

const uint64_t mul_mat_vec_q4_1_f32_f32_subgroup_len = 26116;
const unsigned char mul_mat_vec_q4_1_f32_f32_subgroup_data[] = "mul_mat_vec_q4_1_f32_f32_subgroup";

const uint64_t mul_mat_vec_q4_1_f32_f32_subgroup_no_shmem_len = 24496;
const unsigned char mul_mat_vec_q4_1_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_1_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_0_f16_f32_len = 29232;
const unsigned char mul_mat_vec_q5_0_f16_f32_data[] = "mul_mat_vec_q5_0_f16_f32";

const uint64_t mul_mat_vec_q5_0_f16_f32_subgroup_len = 29360;
const unsigned char mul_mat_vec_q5_0_f16_f32_subgroup_data[] = "mul_mat_vec_q5_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_q5_0_f16_f32_subgroup_no_shmem_len = 27740;
const unsigned char mul_mat_vec_q5_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_0_f32_f32_len = 29024;
const unsigned char mul_mat_vec_q5_0_f32_f32_data[] = "mul_mat_vec_q5_0_f32_f32";

const uint64_t mul_mat_vec_q5_0_f32_f32_subgroup_len = 29152;
const unsigned char mul_mat_vec_q5_0_f32_f32_subgroup_data[] = "mul_mat_vec_q5_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_q5_0_f32_f32_subgroup_no_shmem_len = 27532;
const unsigned char mul_mat_vec_q5_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_1_f16_f32_len = 30652;
const unsigned char mul_mat_vec_q5_1_f16_f32_data[] = "mul_mat_vec_q5_1_f16_f32";

const uint64_t mul_mat_vec_q5_1_f16_f32_subgroup_len = 30780;
const unsigned char mul_mat_vec_q5_1_f16_f32_subgroup_data[] = "mul_mat_vec_q5_1_f16_f32_subgroup";

const uint64_t mul_mat_vec_q5_1_f16_f32_subgroup_no_shmem_len = 29160;
const unsigned char mul_mat_vec_q5_1_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_1_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_1_f32_f32_len = 30444;
const unsigned char mul_mat_vec_q5_1_f32_f32_data[] = "mul_mat_vec_q5_1_f32_f32";

const uint64_t mul_mat_vec_q5_1_f32_f32_subgroup_len = 30572;
const unsigned char mul_mat_vec_q5_1_f32_f32_subgroup_data[] = "mul_mat_vec_q5_1_f32_f32_subgroup";

const uint64_t mul_mat_vec_q5_1_f32_f32_subgroup_no_shmem_len = 28952;
const unsigned char mul_mat_vec_q5_1_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_1_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q8_0_f16_f32_len = 23036;
const unsigned char mul_mat_vec_q8_0_f16_f32_data[] = "mul_mat_vec_q8_0_f16_f32";

const uint64_t mul_mat_vec_q8_0_f16_f32_subgroup_len = 23180;
const unsigned char mul_mat_vec_q8_0_f16_f32_subgroup_data[] = "mul_mat_vec_q8_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_q8_0_f16_f32_subgroup_no_shmem_len = 21560;
const unsigned char mul_mat_vec_q8_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q8_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q8_0_f32_f32_len = 22828;
const unsigned char mul_mat_vec_q8_0_f32_f32_data[] = "mul_mat_vec_q8_0_f32_f32";

const uint64_t mul_mat_vec_q8_0_f32_f32_subgroup_len = 22972;
const unsigned char mul_mat_vec_q8_0_f32_f32_subgroup_data[] = "mul_mat_vec_q8_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_q8_0_f32_f32_subgroup_no_shmem_len = 21352;
const unsigned char mul_mat_vec_q8_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q8_0_f32_f32_subgroup_no_shmem";

const void * arr_dmmv_f32_f16_f32_data[3] = {mul_mat_vec_f32_f16_f32_data, mul_mat_vec_f32_f16_f32_subgroup_data, mul_mat_vec_f32_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_f32_f16_f32_len[3] =  {mul_mat_vec_f32_f16_f32_len,  mul_mat_vec_f32_f16_f32_subgroup_len, mul_mat_vec_f32_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_f16_f16_f32_data[3] = {mul_mat_vec_f16_f16_f32_data, mul_mat_vec_f16_f16_f32_subgroup_data, mul_mat_vec_f16_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_f16_f16_f32_len[3] =  {mul_mat_vec_f16_f16_f32_len,  mul_mat_vec_f16_f16_f32_subgroup_len, mul_mat_vec_f16_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q1_0_f16_f32_data[3] = {mul_mat_vec_q1_0_f16_f32_data, mul_mat_vec_q1_0_f16_f32_subgroup_data, mul_mat_vec_q1_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q1_0_f16_f32_len[3] =  {mul_mat_vec_q1_0_f16_f32_len,  mul_mat_vec_q1_0_f16_f32_subgroup_len, mul_mat_vec_q1_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_0_f16_f32_data[3] = {mul_mat_vec_q2_0_f16_f32_data, mul_mat_vec_q2_0_f16_f32_subgroup_data, mul_mat_vec_q2_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_0_f16_f32_len[3] =  {mul_mat_vec_q2_0_f16_f32_len,  mul_mat_vec_q2_0_f16_f32_subgroup_len, mul_mat_vec_q2_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_0_f16_f32_data[3] = {mul_mat_vec_q4_0_f16_f32_data, mul_mat_vec_q4_0_f16_f32_subgroup_data, mul_mat_vec_q4_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_0_f16_f32_len[3] =  {mul_mat_vec_q4_0_f16_f32_len,  mul_mat_vec_q4_0_f16_f32_subgroup_len, mul_mat_vec_q4_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_1_f16_f32_data[3] = {mul_mat_vec_q4_1_f16_f32_data, mul_mat_vec_q4_1_f16_f32_subgroup_data, mul_mat_vec_q4_1_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_1_f16_f32_len[3] =  {mul_mat_vec_q4_1_f16_f32_len,  mul_mat_vec_q4_1_f16_f32_subgroup_len, mul_mat_vec_q4_1_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_0_f16_f32_data[3] = {mul_mat_vec_q5_0_f16_f32_data, mul_mat_vec_q5_0_f16_f32_subgroup_data, mul_mat_vec_q5_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_0_f16_f32_len[3] =  {mul_mat_vec_q5_0_f16_f32_len,  mul_mat_vec_q5_0_f16_f32_subgroup_len, mul_mat_vec_q5_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_1_f16_f32_data[3] = {mul_mat_vec_q5_1_f16_f32_data, mul_mat_vec_q5_1_f16_f32_subgroup_data, mul_mat_vec_q5_1_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_1_f16_f32_len[3] =  {mul_mat_vec_q5_1_f16_f32_len,  mul_mat_vec_q5_1_f16_f32_subgroup_len, mul_mat_vec_q5_1_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q8_0_f16_f32_data[3] = {mul_mat_vec_q8_0_f16_f32_data, mul_mat_vec_q8_0_f16_f32_subgroup_data, mul_mat_vec_q8_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q8_0_f16_f32_len[3] =  {mul_mat_vec_q8_0_f16_f32_len,  mul_mat_vec_q8_0_f16_f32_subgroup_len, mul_mat_vec_q8_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_k_f16_f32_data[3] = {mul_mat_vec_q2_k_f16_f32_data, mul_mat_vec_q2_k_f16_f32_subgroup_data, mul_mat_vec_q2_k_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_k_f16_f32_len[3] =  {mul_mat_vec_q2_k_f16_f32_len,  mul_mat_vec_q2_k_f16_f32_subgroup_len, mul_mat_vec_q2_k_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q3_k_f16_f32_data[3] = {mul_mat_vec_q3_k_f16_f32_data, mul_mat_vec_q3_k_f16_f32_subgroup_data, mul_mat_vec_q3_k_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q3_k_f16_f32_len[3] =  {mul_mat_vec_q3_k_f16_f32_len,  mul_mat_vec_q3_k_f16_f32_subgroup_len, mul_mat_vec_q3_k_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_k_f16_f32_data[3] = {mul_mat_vec_q4_k_f16_f32_data, mul_mat_vec_q4_k_f16_f32_subgroup_data, mul_mat_vec_q4_k_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_k_f16_f32_len[3] =  {mul_mat_vec_q4_k_f16_f32_len,  mul_mat_vec_q4_k_f16_f32_subgroup_len, mul_mat_vec_q4_k_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_k_f16_f32_data[3] = {mul_mat_vec_q5_k_f16_f32_data, mul_mat_vec_q5_k_f16_f32_subgroup_data, mul_mat_vec_q5_k_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_k_f16_f32_len[3] =  {mul_mat_vec_q5_k_f16_f32_len,  mul_mat_vec_q5_k_f16_f32_subgroup_len, mul_mat_vec_q5_k_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q6_k_f16_f32_data[3] = {mul_mat_vec_q6_k_f16_f32_data, mul_mat_vec_q6_k_f16_f32_subgroup_data, mul_mat_vec_q6_k_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q6_k_f16_f32_len[3] =  {mul_mat_vec_q6_k_f16_f32_len,  mul_mat_vec_q6_k_f16_f32_subgroup_len, mul_mat_vec_q6_k_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_s_f16_f32_data[3] = {mul_mat_vec_iq1_s_f16_f32_data, mul_mat_vec_iq1_s_f16_f32_subgroup_data, mul_mat_vec_iq1_s_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_s_f16_f32_len[3] =  {mul_mat_vec_iq1_s_f16_f32_len,  mul_mat_vec_iq1_s_f16_f32_subgroup_len, mul_mat_vec_iq1_s_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_m_f16_f32_data[3] = {mul_mat_vec_iq1_m_f16_f32_data, mul_mat_vec_iq1_m_f16_f32_subgroup_data, mul_mat_vec_iq1_m_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_m_f16_f32_len[3] =  {mul_mat_vec_iq1_m_f16_f32_len,  mul_mat_vec_iq1_m_f16_f32_subgroup_len, mul_mat_vec_iq1_m_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_xxs_f16_f32_data[3] = {mul_mat_vec_iq2_xxs_f16_f32_data, mul_mat_vec_iq2_xxs_f16_f32_subgroup_data, mul_mat_vec_iq2_xxs_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_xxs_f16_f32_len[3] =  {mul_mat_vec_iq2_xxs_f16_f32_len,  mul_mat_vec_iq2_xxs_f16_f32_subgroup_len, mul_mat_vec_iq2_xxs_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_xs_f16_f32_data[3] = {mul_mat_vec_iq2_xs_f16_f32_data, mul_mat_vec_iq2_xs_f16_f32_subgroup_data, mul_mat_vec_iq2_xs_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_xs_f16_f32_len[3] =  {mul_mat_vec_iq2_xs_f16_f32_len,  mul_mat_vec_iq2_xs_f16_f32_subgroup_len, mul_mat_vec_iq2_xs_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_s_f16_f32_data[3] = {mul_mat_vec_iq2_s_f16_f32_data, mul_mat_vec_iq2_s_f16_f32_subgroup_data, mul_mat_vec_iq2_s_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_s_f16_f32_len[3] =  {mul_mat_vec_iq2_s_f16_f32_len,  mul_mat_vec_iq2_s_f16_f32_subgroup_len, mul_mat_vec_iq2_s_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq3_xxs_f16_f32_data[3] = {mul_mat_vec_iq3_xxs_f16_f32_data, mul_mat_vec_iq3_xxs_f16_f32_subgroup_data, mul_mat_vec_iq3_xxs_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq3_xxs_f16_f32_len[3] =  {mul_mat_vec_iq3_xxs_f16_f32_len,  mul_mat_vec_iq3_xxs_f16_f32_subgroup_len, mul_mat_vec_iq3_xxs_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq3_s_f16_f32_data[3] = {mul_mat_vec_iq3_s_f16_f32_data, mul_mat_vec_iq3_s_f16_f32_subgroup_data, mul_mat_vec_iq3_s_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq3_s_f16_f32_len[3] =  {mul_mat_vec_iq3_s_f16_f32_len,  mul_mat_vec_iq3_s_f16_f32_subgroup_len, mul_mat_vec_iq3_s_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq4_xs_f16_f32_data[3] = {mul_mat_vec_iq4_xs_f16_f32_data, mul_mat_vec_iq4_xs_f16_f32_subgroup_data, mul_mat_vec_iq4_xs_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq4_xs_f16_f32_len[3] =  {mul_mat_vec_iq4_xs_f16_f32_len,  mul_mat_vec_iq4_xs_f16_f32_subgroup_len, mul_mat_vec_iq4_xs_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq4_nl_f16_f32_data[3] = {mul_mat_vec_iq4_nl_f16_f32_data, mul_mat_vec_iq4_nl_f16_f32_subgroup_data, mul_mat_vec_iq4_nl_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq4_nl_f16_f32_len[3] =  {mul_mat_vec_iq4_nl_f16_f32_len,  mul_mat_vec_iq4_nl_f16_f32_subgroup_len, mul_mat_vec_iq4_nl_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_mxfp4_f16_f32_data[3] = {mul_mat_vec_mxfp4_f16_f32_data, mul_mat_vec_mxfp4_f16_f32_subgroup_data, mul_mat_vec_mxfp4_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_mxfp4_f16_f32_len[3] =  {mul_mat_vec_mxfp4_f16_f32_len,  mul_mat_vec_mxfp4_f16_f32_subgroup_len, mul_mat_vec_mxfp4_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_nvfp4_f16_f32_data[3] = {mul_mat_vec_nvfp4_f16_f32_data, mul_mat_vec_nvfp4_f16_f32_subgroup_data, mul_mat_vec_nvfp4_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_nvfp4_f16_f32_len[3] =  {mul_mat_vec_nvfp4_f16_f32_len,  mul_mat_vec_nvfp4_f16_f32_subgroup_len, mul_mat_vec_nvfp4_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_tq1_0_f16_f32_data[3] = {mul_mat_vec_tq1_0_f16_f32_data, mul_mat_vec_tq1_0_f16_f32_subgroup_data, mul_mat_vec_tq1_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_tq1_0_f16_f32_len[3] =  {mul_mat_vec_tq1_0_f16_f32_len,  mul_mat_vec_tq1_0_f16_f32_subgroup_len, mul_mat_vec_tq1_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_tq2_0_f16_f32_data[3] = {mul_mat_vec_tq2_0_f16_f32_data, mul_mat_vec_tq2_0_f16_f32_subgroup_data, mul_mat_vec_tq2_0_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_tq2_0_f16_f32_len[3] =  {mul_mat_vec_tq2_0_f16_f32_len,  mul_mat_vec_tq2_0_f16_f32_subgroup_len, mul_mat_vec_tq2_0_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_bf16_f16_f32_data[3] = {mul_mat_vec_bf16_f16_f32_data, mul_mat_vec_bf16_f16_f32_subgroup_data, mul_mat_vec_bf16_f16_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_bf16_f16_f32_len[3] =  {mul_mat_vec_bf16_f16_f32_len,  mul_mat_vec_bf16_f16_f32_subgroup_len, mul_mat_vec_bf16_f16_f32_subgroup_no_shmem_len};
const void * arr_dmmv_f32_f32_f32_data[3] = {mul_mat_vec_f32_f32_f32_data, mul_mat_vec_f32_f32_f32_subgroup_data, mul_mat_vec_f32_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_f32_f32_f32_len[3] =  {mul_mat_vec_f32_f32_f32_len,  mul_mat_vec_f32_f32_f32_subgroup_len, mul_mat_vec_f32_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_f32_f32_f32_data[3] = {mul_mat_vec_id_f32_f32_f32_data, mul_mat_vec_id_f32_f32_f32_subgroup_data, mul_mat_vec_id_f32_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_f32_f32_f32_len[3] =  {mul_mat_vec_id_f32_f32_f32_len,  mul_mat_vec_id_f32_f32_f32_subgroup_len, mul_mat_vec_id_f32_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_f16_f32_f32_data[3] = {mul_mat_vec_f16_f32_f32_data, mul_mat_vec_f16_f32_f32_subgroup_data, mul_mat_vec_f16_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_f16_f32_f32_len[3] =  {mul_mat_vec_f16_f32_f32_len,  mul_mat_vec_f16_f32_f32_subgroup_len, mul_mat_vec_f16_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_f16_f32_f32_data[3] = {mul_mat_vec_id_f16_f32_f32_data, mul_mat_vec_id_f16_f32_f32_subgroup_data, mul_mat_vec_id_f16_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_f16_f32_f32_len[3] =  {mul_mat_vec_id_f16_f32_f32_len,  mul_mat_vec_id_f16_f32_f32_subgroup_len, mul_mat_vec_id_f16_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q1_0_f32_f32_data[3] = {mul_mat_vec_q1_0_f32_f32_data, mul_mat_vec_q1_0_f32_f32_subgroup_data, mul_mat_vec_q1_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q1_0_f32_f32_len[3] =  {mul_mat_vec_q1_0_f32_f32_len,  mul_mat_vec_q1_0_f32_f32_subgroup_len, mul_mat_vec_q1_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q1_0_f32_f32_data[3] = {mul_mat_vec_id_q1_0_f32_f32_data, mul_mat_vec_id_q1_0_f32_f32_subgroup_data, mul_mat_vec_id_q1_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q1_0_f32_f32_len[3] =  {mul_mat_vec_id_q1_0_f32_f32_len,  mul_mat_vec_id_q1_0_f32_f32_subgroup_len, mul_mat_vec_id_q1_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_0_f32_f32_data[3] = {mul_mat_vec_q2_0_f32_f32_data, mul_mat_vec_q2_0_f32_f32_subgroup_data, mul_mat_vec_q2_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_0_f32_f32_len[3] =  {mul_mat_vec_q2_0_f32_f32_len,  mul_mat_vec_q2_0_f32_f32_subgroup_len, mul_mat_vec_q2_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q2_0_f32_f32_data[3] = {mul_mat_vec_id_q2_0_f32_f32_data, mul_mat_vec_id_q2_0_f32_f32_subgroup_data, mul_mat_vec_id_q2_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q2_0_f32_f32_len[3] =  {mul_mat_vec_id_q2_0_f32_f32_len,  mul_mat_vec_id_q2_0_f32_f32_subgroup_len, mul_mat_vec_id_q2_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_0_f32_f32_data[3] = {mul_mat_vec_q4_0_f32_f32_data, mul_mat_vec_q4_0_f32_f32_subgroup_data, mul_mat_vec_q4_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_0_f32_f32_len[3] =  {mul_mat_vec_q4_0_f32_f32_len,  mul_mat_vec_q4_0_f32_f32_subgroup_len, mul_mat_vec_q4_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_0_f32_f32_data[3] = {mul_mat_vec_id_q4_0_f32_f32_data, mul_mat_vec_id_q4_0_f32_f32_subgroup_data, mul_mat_vec_id_q4_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_0_f32_f32_len[3] =  {mul_mat_vec_id_q4_0_f32_f32_len,  mul_mat_vec_id_q4_0_f32_f32_subgroup_len, mul_mat_vec_id_q4_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_1_f32_f32_data[3] = {mul_mat_vec_q4_1_f32_f32_data, mul_mat_vec_q4_1_f32_f32_subgroup_data, mul_mat_vec_q4_1_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_1_f32_f32_len[3] =  {mul_mat_vec_q4_1_f32_f32_len,  mul_mat_vec_q4_1_f32_f32_subgroup_len, mul_mat_vec_q4_1_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_1_f32_f32_data[3] = {mul_mat_vec_id_q4_1_f32_f32_data, mul_mat_vec_id_q4_1_f32_f32_subgroup_data, mul_mat_vec_id_q4_1_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_1_f32_f32_len[3] =  {mul_mat_vec_id_q4_1_f32_f32_len,  mul_mat_vec_id_q4_1_f32_f32_subgroup_len, mul_mat_vec_id_q4_1_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_0_f32_f32_data[3] = {mul_mat_vec_q5_0_f32_f32_data, mul_mat_vec_q5_0_f32_f32_subgroup_data, mul_mat_vec_q5_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_0_f32_f32_len[3] =  {mul_mat_vec_q5_0_f32_f32_len,  mul_mat_vec_q5_0_f32_f32_subgroup_len, mul_mat_vec_q5_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_0_f32_f32_data[3] = {mul_mat_vec_id_q5_0_f32_f32_data, mul_mat_vec_id_q5_0_f32_f32_subgroup_data, mul_mat_vec_id_q5_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_0_f32_f32_len[3] =  {mul_mat_vec_id_q5_0_f32_f32_len,  mul_mat_vec_id_q5_0_f32_f32_subgroup_len, mul_mat_vec_id_q5_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_1_f32_f32_data[3] = {mul_mat_vec_q5_1_f32_f32_data, mul_mat_vec_q5_1_f32_f32_subgroup_data, mul_mat_vec_q5_1_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_1_f32_f32_len[3] =  {mul_mat_vec_q5_1_f32_f32_len,  mul_mat_vec_q5_1_f32_f32_subgroup_len, mul_mat_vec_q5_1_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_1_f32_f32_data[3] = {mul_mat_vec_id_q5_1_f32_f32_data, mul_mat_vec_id_q5_1_f32_f32_subgroup_data, mul_mat_vec_id_q5_1_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_1_f32_f32_len[3] =  {mul_mat_vec_id_q5_1_f32_f32_len,  mul_mat_vec_id_q5_1_f32_f32_subgroup_len, mul_mat_vec_id_q5_1_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q8_0_f32_f32_data[3] = {mul_mat_vec_q8_0_f32_f32_data, mul_mat_vec_q8_0_f32_f32_subgroup_data, mul_mat_vec_q8_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q8_0_f32_f32_len[3] =  {mul_mat_vec_q8_0_f32_f32_len,  mul_mat_vec_q8_0_f32_f32_subgroup_len, mul_mat_vec_q8_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q8_0_f32_f32_data[3] = {mul_mat_vec_id_q8_0_f32_f32_data, mul_mat_vec_id_q8_0_f32_f32_subgroup_data, mul_mat_vec_id_q8_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q8_0_f32_f32_len[3] =  {mul_mat_vec_id_q8_0_f32_f32_len,  mul_mat_vec_id_q8_0_f32_f32_subgroup_len, mul_mat_vec_id_q8_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_k_f32_f32_data[3] = {mul_mat_vec_q2_k_f32_f32_data, mul_mat_vec_q2_k_f32_f32_subgroup_data, mul_mat_vec_q2_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_k_f32_f32_len[3] =  {mul_mat_vec_q2_k_f32_f32_len,  mul_mat_vec_q2_k_f32_f32_subgroup_len, mul_mat_vec_q2_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q2_k_f32_f32_data[3] = {mul_mat_vec_id_q2_k_f32_f32_data, mul_mat_vec_id_q2_k_f32_f32_subgroup_data, mul_mat_vec_id_q2_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q2_k_f32_f32_len[3] =  {mul_mat_vec_id_q2_k_f32_f32_len,  mul_mat_vec_id_q2_k_f32_f32_subgroup_len, mul_mat_vec_id_q2_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q3_k_f32_f32_data[3] = {mul_mat_vec_q3_k_f32_f32_data, mul_mat_vec_q3_k_f32_f32_subgroup_data, mul_mat_vec_q3_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q3_k_f32_f32_len[3] =  {mul_mat_vec_q3_k_f32_f32_len,  mul_mat_vec_q3_k_f32_f32_subgroup_len, mul_mat_vec_q3_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q3_k_f32_f32_data[3] = {mul_mat_vec_id_q3_k_f32_f32_data, mul_mat_vec_id_q3_k_f32_f32_subgroup_data, mul_mat_vec_id_q3_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q3_k_f32_f32_len[3] =  {mul_mat_vec_id_q3_k_f32_f32_len,  mul_mat_vec_id_q3_k_f32_f32_subgroup_len, mul_mat_vec_id_q3_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_k_f32_f32_data[3] = {mul_mat_vec_q4_k_f32_f32_data, mul_mat_vec_q4_k_f32_f32_subgroup_data, mul_mat_vec_q4_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_k_f32_f32_len[3] =  {mul_mat_vec_q4_k_f32_f32_len,  mul_mat_vec_q4_k_f32_f32_subgroup_len, mul_mat_vec_q4_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_k_f32_f32_data[3] = {mul_mat_vec_id_q4_k_f32_f32_data, mul_mat_vec_id_q4_k_f32_f32_subgroup_data, mul_mat_vec_id_q4_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_k_f32_f32_len[3] =  {mul_mat_vec_id_q4_k_f32_f32_len,  mul_mat_vec_id_q4_k_f32_f32_subgroup_len, mul_mat_vec_id_q4_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_k_f32_f32_data[3] = {mul_mat_vec_q5_k_f32_f32_data, mul_mat_vec_q5_k_f32_f32_subgroup_data, mul_mat_vec_q5_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_k_f32_f32_len[3] =  {mul_mat_vec_q5_k_f32_f32_len,  mul_mat_vec_q5_k_f32_f32_subgroup_len, mul_mat_vec_q5_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_k_f32_f32_data[3] = {mul_mat_vec_id_q5_k_f32_f32_data, mul_mat_vec_id_q5_k_f32_f32_subgroup_data, mul_mat_vec_id_q5_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_k_f32_f32_len[3] =  {mul_mat_vec_id_q5_k_f32_f32_len,  mul_mat_vec_id_q5_k_f32_f32_subgroup_len, mul_mat_vec_id_q5_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q6_k_f32_f32_data[3] = {mul_mat_vec_q6_k_f32_f32_data, mul_mat_vec_q6_k_f32_f32_subgroup_data, mul_mat_vec_q6_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q6_k_f32_f32_len[3] =  {mul_mat_vec_q6_k_f32_f32_len,  mul_mat_vec_q6_k_f32_f32_subgroup_len, mul_mat_vec_q6_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q6_k_f32_f32_data[3] = {mul_mat_vec_id_q6_k_f32_f32_data, mul_mat_vec_id_q6_k_f32_f32_subgroup_data, mul_mat_vec_id_q6_k_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q6_k_f32_f32_len[3] =  {mul_mat_vec_id_q6_k_f32_f32_len,  mul_mat_vec_id_q6_k_f32_f32_subgroup_len, mul_mat_vec_id_q6_k_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_s_f32_f32_data[3] = {mul_mat_vec_iq1_s_f32_f32_data, mul_mat_vec_iq1_s_f32_f32_subgroup_data, mul_mat_vec_iq1_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_s_f32_f32_len[3] =  {mul_mat_vec_iq1_s_f32_f32_len,  mul_mat_vec_iq1_s_f32_f32_subgroup_len, mul_mat_vec_iq1_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq1_s_f32_f32_data[3] = {mul_mat_vec_id_iq1_s_f32_f32_data, mul_mat_vec_id_iq1_s_f32_f32_subgroup_data, mul_mat_vec_id_iq1_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq1_s_f32_f32_len[3] =  {mul_mat_vec_id_iq1_s_f32_f32_len,  mul_mat_vec_id_iq1_s_f32_f32_subgroup_len, mul_mat_vec_id_iq1_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_m_f32_f32_data[3] = {mul_mat_vec_iq1_m_f32_f32_data, mul_mat_vec_iq1_m_f32_f32_subgroup_data, mul_mat_vec_iq1_m_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_m_f32_f32_len[3] =  {mul_mat_vec_iq1_m_f32_f32_len,  mul_mat_vec_iq1_m_f32_f32_subgroup_len, mul_mat_vec_iq1_m_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq1_m_f32_f32_data[3] = {mul_mat_vec_id_iq1_m_f32_f32_data, mul_mat_vec_id_iq1_m_f32_f32_subgroup_data, mul_mat_vec_id_iq1_m_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq1_m_f32_f32_len[3] =  {mul_mat_vec_id_iq1_m_f32_f32_len,  mul_mat_vec_id_iq1_m_f32_f32_subgroup_len, mul_mat_vec_id_iq1_m_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_xxs_f32_f32_data[3] = {mul_mat_vec_iq2_xxs_f32_f32_data, mul_mat_vec_iq2_xxs_f32_f32_subgroup_data, mul_mat_vec_iq2_xxs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_xxs_f32_f32_len[3] =  {mul_mat_vec_iq2_xxs_f32_f32_len,  mul_mat_vec_iq2_xxs_f32_f32_subgroup_len, mul_mat_vec_iq2_xxs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq2_xxs_f32_f32_data[3] = {mul_mat_vec_id_iq2_xxs_f32_f32_data, mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_data, mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq2_xxs_f32_f32_len[3] =  {mul_mat_vec_id_iq2_xxs_f32_f32_len,  mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_len, mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_xs_f32_f32_data[3] = {mul_mat_vec_iq2_xs_f32_f32_data, mul_mat_vec_iq2_xs_f32_f32_subgroup_data, mul_mat_vec_iq2_xs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_xs_f32_f32_len[3] =  {mul_mat_vec_iq2_xs_f32_f32_len,  mul_mat_vec_iq2_xs_f32_f32_subgroup_len, mul_mat_vec_iq2_xs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq2_xs_f32_f32_data[3] = {mul_mat_vec_id_iq2_xs_f32_f32_data, mul_mat_vec_id_iq2_xs_f32_f32_subgroup_data, mul_mat_vec_id_iq2_xs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq2_xs_f32_f32_len[3] =  {mul_mat_vec_id_iq2_xs_f32_f32_len,  mul_mat_vec_id_iq2_xs_f32_f32_subgroup_len, mul_mat_vec_id_iq2_xs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq2_s_f32_f32_data[3] = {mul_mat_vec_iq2_s_f32_f32_data, mul_mat_vec_iq2_s_f32_f32_subgroup_data, mul_mat_vec_iq2_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq2_s_f32_f32_len[3] =  {mul_mat_vec_iq2_s_f32_f32_len,  mul_mat_vec_iq2_s_f32_f32_subgroup_len, mul_mat_vec_iq2_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq2_s_f32_f32_data[3] = {mul_mat_vec_id_iq2_s_f32_f32_data, mul_mat_vec_id_iq2_s_f32_f32_subgroup_data, mul_mat_vec_id_iq2_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq2_s_f32_f32_len[3] =  {mul_mat_vec_id_iq2_s_f32_f32_len,  mul_mat_vec_id_iq2_s_f32_f32_subgroup_len, mul_mat_vec_id_iq2_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq3_xxs_f32_f32_data[3] = {mul_mat_vec_iq3_xxs_f32_f32_data, mul_mat_vec_iq3_xxs_f32_f32_subgroup_data, mul_mat_vec_iq3_xxs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq3_xxs_f32_f32_len[3] =  {mul_mat_vec_iq3_xxs_f32_f32_len,  mul_mat_vec_iq3_xxs_f32_f32_subgroup_len, mul_mat_vec_iq3_xxs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq3_xxs_f32_f32_data[3] = {mul_mat_vec_id_iq3_xxs_f32_f32_data, mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_data, mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq3_xxs_f32_f32_len[3] =  {mul_mat_vec_id_iq3_xxs_f32_f32_len,  mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_len, mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq3_s_f32_f32_data[3] = {mul_mat_vec_iq3_s_f32_f32_data, mul_mat_vec_iq3_s_f32_f32_subgroup_data, mul_mat_vec_iq3_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq3_s_f32_f32_len[3] =  {mul_mat_vec_iq3_s_f32_f32_len,  mul_mat_vec_iq3_s_f32_f32_subgroup_len, mul_mat_vec_iq3_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq3_s_f32_f32_data[3] = {mul_mat_vec_id_iq3_s_f32_f32_data, mul_mat_vec_id_iq3_s_f32_f32_subgroup_data, mul_mat_vec_id_iq3_s_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq3_s_f32_f32_len[3] =  {mul_mat_vec_id_iq3_s_f32_f32_len,  mul_mat_vec_id_iq3_s_f32_f32_subgroup_len, mul_mat_vec_id_iq3_s_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq4_xs_f32_f32_data[3] = {mul_mat_vec_iq4_xs_f32_f32_data, mul_mat_vec_iq4_xs_f32_f32_subgroup_data, mul_mat_vec_iq4_xs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq4_xs_f32_f32_len[3] =  {mul_mat_vec_iq4_xs_f32_f32_len,  mul_mat_vec_iq4_xs_f32_f32_subgroup_len, mul_mat_vec_iq4_xs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq4_xs_f32_f32_data[3] = {mul_mat_vec_id_iq4_xs_f32_f32_data, mul_mat_vec_id_iq4_xs_f32_f32_subgroup_data, mul_mat_vec_id_iq4_xs_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq4_xs_f32_f32_len[3] =  {mul_mat_vec_id_iq4_xs_f32_f32_len,  mul_mat_vec_id_iq4_xs_f32_f32_subgroup_len, mul_mat_vec_id_iq4_xs_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq4_nl_f32_f32_data[3] = {mul_mat_vec_iq4_nl_f32_f32_data, mul_mat_vec_iq4_nl_f32_f32_subgroup_data, mul_mat_vec_iq4_nl_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq4_nl_f32_f32_len[3] =  {mul_mat_vec_iq4_nl_f32_f32_len,  mul_mat_vec_iq4_nl_f32_f32_subgroup_len, mul_mat_vec_iq4_nl_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq4_nl_f32_f32_data[3] = {mul_mat_vec_id_iq4_nl_f32_f32_data, mul_mat_vec_id_iq4_nl_f32_f32_subgroup_data, mul_mat_vec_id_iq4_nl_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq4_nl_f32_f32_len[3] =  {mul_mat_vec_id_iq4_nl_f32_f32_len,  mul_mat_vec_id_iq4_nl_f32_f32_subgroup_len, mul_mat_vec_id_iq4_nl_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_mxfp4_f32_f32_data[3] = {mul_mat_vec_mxfp4_f32_f32_data, mul_mat_vec_mxfp4_f32_f32_subgroup_data, mul_mat_vec_mxfp4_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_mxfp4_f32_f32_len[3] =  {mul_mat_vec_mxfp4_f32_f32_len,  mul_mat_vec_mxfp4_f32_f32_subgroup_len, mul_mat_vec_mxfp4_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_mxfp4_f32_f32_data[3] = {mul_mat_vec_id_mxfp4_f32_f32_data, mul_mat_vec_id_mxfp4_f32_f32_subgroup_data, mul_mat_vec_id_mxfp4_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_mxfp4_f32_f32_len[3] =  {mul_mat_vec_id_mxfp4_f32_f32_len,  mul_mat_vec_id_mxfp4_f32_f32_subgroup_len, mul_mat_vec_id_mxfp4_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_nvfp4_f32_f32_data[3] = {mul_mat_vec_nvfp4_f32_f32_data, mul_mat_vec_nvfp4_f32_f32_subgroup_data, mul_mat_vec_nvfp4_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_nvfp4_f32_f32_len[3] =  {mul_mat_vec_nvfp4_f32_f32_len,  mul_mat_vec_nvfp4_f32_f32_subgroup_len, mul_mat_vec_nvfp4_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_nvfp4_f32_f32_data[3] = {mul_mat_vec_id_nvfp4_f32_f32_data, mul_mat_vec_id_nvfp4_f32_f32_subgroup_data, mul_mat_vec_id_nvfp4_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_nvfp4_f32_f32_len[3] =  {mul_mat_vec_id_nvfp4_f32_f32_len,  mul_mat_vec_id_nvfp4_f32_f32_subgroup_len, mul_mat_vec_id_nvfp4_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_tq1_0_f32_f32_data[3] = {mul_mat_vec_tq1_0_f32_f32_data, mul_mat_vec_tq1_0_f32_f32_subgroup_data, mul_mat_vec_tq1_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_tq1_0_f32_f32_len[3] =  {mul_mat_vec_tq1_0_f32_f32_len,  mul_mat_vec_tq1_0_f32_f32_subgroup_len, mul_mat_vec_tq1_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_tq1_0_f32_f32_data[3] = {mul_mat_vec_id_tq1_0_f32_f32_data, mul_mat_vec_id_tq1_0_f32_f32_subgroup_data, mul_mat_vec_id_tq1_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_tq1_0_f32_f32_len[3] =  {mul_mat_vec_id_tq1_0_f32_f32_len,  mul_mat_vec_id_tq1_0_f32_f32_subgroup_len, mul_mat_vec_id_tq1_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_tq2_0_f32_f32_data[3] = {mul_mat_vec_tq2_0_f32_f32_data, mul_mat_vec_tq2_0_f32_f32_subgroup_data, mul_mat_vec_tq2_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_tq2_0_f32_f32_len[3] =  {mul_mat_vec_tq2_0_f32_f32_len,  mul_mat_vec_tq2_0_f32_f32_subgroup_len, mul_mat_vec_tq2_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_tq2_0_f32_f32_data[3] = {mul_mat_vec_id_tq2_0_f32_f32_data, mul_mat_vec_id_tq2_0_f32_f32_subgroup_data, mul_mat_vec_id_tq2_0_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_tq2_0_f32_f32_len[3] =  {mul_mat_vec_id_tq2_0_f32_f32_len,  mul_mat_vec_id_tq2_0_f32_f32_subgroup_len, mul_mat_vec_id_tq2_0_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_bf16_f32_f32_data[3] = {mul_mat_vec_bf16_f32_f32_data, mul_mat_vec_bf16_f32_f32_subgroup_data, mul_mat_vec_bf16_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_bf16_f32_f32_len[3] =  {mul_mat_vec_bf16_f32_f32_len,  mul_mat_vec_bf16_f32_f32_subgroup_len, mul_mat_vec_bf16_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_bf16_f32_f32_data[3] = {mul_mat_vec_id_bf16_f32_f32_data, mul_mat_vec_id_bf16_f32_f32_subgroup_data, mul_mat_vec_id_bf16_f32_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_bf16_f32_f32_len[3] =  {mul_mat_vec_id_bf16_f32_f32_len,  mul_mat_vec_id_bf16_f32_f32_subgroup_len, mul_mat_vec_id_bf16_f32_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_0_q8_1_f32_data[3] = {mul_mat_vec_q2_0_q8_1_f32_data, mul_mat_vec_q2_0_q8_1_f32_subgroup_data, mul_mat_vec_q2_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_0_q8_1_f32_len[3] =  {mul_mat_vec_q2_0_q8_1_f32_len,  mul_mat_vec_q2_0_q8_1_f32_subgroup_len, mul_mat_vec_q2_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q2_0_q8_1_f32_data[3] = {mul_mat_vec_id_q2_0_q8_1_f32_data, mul_mat_vec_id_q2_0_q8_1_f32_subgroup_data, mul_mat_vec_id_q2_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q2_0_q8_1_f32_len[3] =  {mul_mat_vec_id_q2_0_q8_1_f32_len,  mul_mat_vec_id_q2_0_q8_1_f32_subgroup_len, mul_mat_vec_id_q2_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_0_q8_1_f32_data[3] = {mul_mat_vec_q4_0_q8_1_f32_data, mul_mat_vec_q4_0_q8_1_f32_subgroup_data, mul_mat_vec_q4_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_0_q8_1_f32_len[3] =  {mul_mat_vec_q4_0_q8_1_f32_len,  mul_mat_vec_q4_0_q8_1_f32_subgroup_len, mul_mat_vec_q4_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_0_q8_1_f32_data[3] = {mul_mat_vec_id_q4_0_q8_1_f32_data, mul_mat_vec_id_q4_0_q8_1_f32_subgroup_data, mul_mat_vec_id_q4_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_0_q8_1_f32_len[3] =  {mul_mat_vec_id_q4_0_q8_1_f32_len,  mul_mat_vec_id_q4_0_q8_1_f32_subgroup_len, mul_mat_vec_id_q4_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_1_q8_1_f32_data[3] = {mul_mat_vec_q4_1_q8_1_f32_data, mul_mat_vec_q4_1_q8_1_f32_subgroup_data, mul_mat_vec_q4_1_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_1_q8_1_f32_len[3] =  {mul_mat_vec_q4_1_q8_1_f32_len,  mul_mat_vec_q4_1_q8_1_f32_subgroup_len, mul_mat_vec_q4_1_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_1_q8_1_f32_data[3] = {mul_mat_vec_id_q4_1_q8_1_f32_data, mul_mat_vec_id_q4_1_q8_1_f32_subgroup_data, mul_mat_vec_id_q4_1_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_1_q8_1_f32_len[3] =  {mul_mat_vec_id_q4_1_q8_1_f32_len,  mul_mat_vec_id_q4_1_q8_1_f32_subgroup_len, mul_mat_vec_id_q4_1_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_0_q8_1_f32_data[3] = {mul_mat_vec_q5_0_q8_1_f32_data, mul_mat_vec_q5_0_q8_1_f32_subgroup_data, mul_mat_vec_q5_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_0_q8_1_f32_len[3] =  {mul_mat_vec_q5_0_q8_1_f32_len,  mul_mat_vec_q5_0_q8_1_f32_subgroup_len, mul_mat_vec_q5_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_0_q8_1_f32_data[3] = {mul_mat_vec_id_q5_0_q8_1_f32_data, mul_mat_vec_id_q5_0_q8_1_f32_subgroup_data, mul_mat_vec_id_q5_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_0_q8_1_f32_len[3] =  {mul_mat_vec_id_q5_0_q8_1_f32_len,  mul_mat_vec_id_q5_0_q8_1_f32_subgroup_len, mul_mat_vec_id_q5_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_1_q8_1_f32_data[3] = {mul_mat_vec_q5_1_q8_1_f32_data, mul_mat_vec_q5_1_q8_1_f32_subgroup_data, mul_mat_vec_q5_1_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_1_q8_1_f32_len[3] =  {mul_mat_vec_q5_1_q8_1_f32_len,  mul_mat_vec_q5_1_q8_1_f32_subgroup_len, mul_mat_vec_q5_1_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_1_q8_1_f32_data[3] = {mul_mat_vec_id_q5_1_q8_1_f32_data, mul_mat_vec_id_q5_1_q8_1_f32_subgroup_data, mul_mat_vec_id_q5_1_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_1_q8_1_f32_len[3] =  {mul_mat_vec_id_q5_1_q8_1_f32_len,  mul_mat_vec_id_q5_1_q8_1_f32_subgroup_len, mul_mat_vec_id_q5_1_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q8_0_q8_1_f32_data[3] = {mul_mat_vec_q8_0_q8_1_f32_data, mul_mat_vec_q8_0_q8_1_f32_subgroup_data, mul_mat_vec_q8_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q8_0_q8_1_f32_len[3] =  {mul_mat_vec_q8_0_q8_1_f32_len,  mul_mat_vec_q8_0_q8_1_f32_subgroup_len, mul_mat_vec_q8_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q8_0_q8_1_f32_data[3] = {mul_mat_vec_id_q8_0_q8_1_f32_data, mul_mat_vec_id_q8_0_q8_1_f32_subgroup_data, mul_mat_vec_id_q8_0_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q8_0_q8_1_f32_len[3] =  {mul_mat_vec_id_q8_0_q8_1_f32_len,  mul_mat_vec_id_q8_0_q8_1_f32_subgroup_len, mul_mat_vec_id_q8_0_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q2_k_q8_1_f32_data[3] = {mul_mat_vec_q2_k_q8_1_f32_data, mul_mat_vec_q2_k_q8_1_f32_subgroup_data, mul_mat_vec_q2_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q2_k_q8_1_f32_len[3] =  {mul_mat_vec_q2_k_q8_1_f32_len,  mul_mat_vec_q2_k_q8_1_f32_subgroup_len, mul_mat_vec_q2_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q2_k_q8_1_f32_data[3] = {mul_mat_vec_id_q2_k_q8_1_f32_data, mul_mat_vec_id_q2_k_q8_1_f32_subgroup_data, mul_mat_vec_id_q2_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q2_k_q8_1_f32_len[3] =  {mul_mat_vec_id_q2_k_q8_1_f32_len,  mul_mat_vec_id_q2_k_q8_1_f32_subgroup_len, mul_mat_vec_id_q2_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q3_k_q8_1_f32_data[3] = {mul_mat_vec_q3_k_q8_1_f32_data, mul_mat_vec_q3_k_q8_1_f32_subgroup_data, mul_mat_vec_q3_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q3_k_q8_1_f32_len[3] =  {mul_mat_vec_q3_k_q8_1_f32_len,  mul_mat_vec_q3_k_q8_1_f32_subgroup_len, mul_mat_vec_q3_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q3_k_q8_1_f32_data[3] = {mul_mat_vec_id_q3_k_q8_1_f32_data, mul_mat_vec_id_q3_k_q8_1_f32_subgroup_data, mul_mat_vec_id_q3_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q3_k_q8_1_f32_len[3] =  {mul_mat_vec_id_q3_k_q8_1_f32_len,  mul_mat_vec_id_q3_k_q8_1_f32_subgroup_len, mul_mat_vec_id_q3_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q4_k_q8_1_f32_data[3] = {mul_mat_vec_q4_k_q8_1_f32_data, mul_mat_vec_q4_k_q8_1_f32_subgroup_data, mul_mat_vec_q4_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q4_k_q8_1_f32_len[3] =  {mul_mat_vec_q4_k_q8_1_f32_len,  mul_mat_vec_q4_k_q8_1_f32_subgroup_len, mul_mat_vec_q4_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q4_k_q8_1_f32_data[3] = {mul_mat_vec_id_q4_k_q8_1_f32_data, mul_mat_vec_id_q4_k_q8_1_f32_subgroup_data, mul_mat_vec_id_q4_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q4_k_q8_1_f32_len[3] =  {mul_mat_vec_id_q4_k_q8_1_f32_len,  mul_mat_vec_id_q4_k_q8_1_f32_subgroup_len, mul_mat_vec_id_q4_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q5_k_q8_1_f32_data[3] = {mul_mat_vec_q5_k_q8_1_f32_data, mul_mat_vec_q5_k_q8_1_f32_subgroup_data, mul_mat_vec_q5_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q5_k_q8_1_f32_len[3] =  {mul_mat_vec_q5_k_q8_1_f32_len,  mul_mat_vec_q5_k_q8_1_f32_subgroup_len, mul_mat_vec_q5_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q5_k_q8_1_f32_data[3] = {mul_mat_vec_id_q5_k_q8_1_f32_data, mul_mat_vec_id_q5_k_q8_1_f32_subgroup_data, mul_mat_vec_id_q5_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q5_k_q8_1_f32_len[3] =  {mul_mat_vec_id_q5_k_q8_1_f32_len,  mul_mat_vec_id_q5_k_q8_1_f32_subgroup_len, mul_mat_vec_id_q5_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_q6_k_q8_1_f32_data[3] = {mul_mat_vec_q6_k_q8_1_f32_data, mul_mat_vec_q6_k_q8_1_f32_subgroup_data, mul_mat_vec_q6_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_q6_k_q8_1_f32_len[3] =  {mul_mat_vec_q6_k_q8_1_f32_len,  mul_mat_vec_q6_k_q8_1_f32_subgroup_len, mul_mat_vec_q6_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_q6_k_q8_1_f32_data[3] = {mul_mat_vec_id_q6_k_q8_1_f32_data, mul_mat_vec_id_q6_k_q8_1_f32_subgroup_data, mul_mat_vec_id_q6_k_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_q6_k_q8_1_f32_len[3] =  {mul_mat_vec_id_q6_k_q8_1_f32_len,  mul_mat_vec_id_q6_k_q8_1_f32_subgroup_len, mul_mat_vec_id_q6_k_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_s_q8_1_f32_data[3] = {mul_mat_vec_iq1_s_q8_1_f32_data, mul_mat_vec_iq1_s_q8_1_f32_subgroup_data, mul_mat_vec_iq1_s_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_s_q8_1_f32_len[3] =  {mul_mat_vec_iq1_s_q8_1_f32_len,  mul_mat_vec_iq1_s_q8_1_f32_subgroup_len, mul_mat_vec_iq1_s_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq1_s_q8_1_f32_data[3] = {mul_mat_vec_id_iq1_s_q8_1_f32_data, mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_data, mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq1_s_q8_1_f32_len[3] =  {mul_mat_vec_id_iq1_s_q8_1_f32_len,  mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_len, mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq1_m_q8_1_f32_data[3] = {mul_mat_vec_iq1_m_q8_1_f32_data, mul_mat_vec_iq1_m_q8_1_f32_subgroup_data, mul_mat_vec_iq1_m_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq1_m_q8_1_f32_len[3] =  {mul_mat_vec_iq1_m_q8_1_f32_len,  mul_mat_vec_iq1_m_q8_1_f32_subgroup_len, mul_mat_vec_iq1_m_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq1_m_q8_1_f32_data[3] = {mul_mat_vec_id_iq1_m_q8_1_f32_data, mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_data, mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq1_m_q8_1_f32_len[3] =  {mul_mat_vec_id_iq1_m_q8_1_f32_len,  mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_len, mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_iq4_xs_q8_1_f32_data[3] = {mul_mat_vec_iq4_xs_q8_1_f32_data, mul_mat_vec_iq4_xs_q8_1_f32_subgroup_data, mul_mat_vec_iq4_xs_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_iq4_xs_q8_1_f32_len[3] =  {mul_mat_vec_iq4_xs_q8_1_f32_len,  mul_mat_vec_iq4_xs_q8_1_f32_subgroup_len, mul_mat_vec_iq4_xs_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_iq4_xs_q8_1_f32_data[3] = {mul_mat_vec_id_iq4_xs_q8_1_f32_data, mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_data, mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_iq4_xs_q8_1_f32_len[3] =  {mul_mat_vec_id_iq4_xs_q8_1_f32_len,  mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_len, mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_mxfp4_q8_1_f32_data[3] = {mul_mat_vec_mxfp4_q8_1_f32_data, mul_mat_vec_mxfp4_q8_1_f32_subgroup_data, mul_mat_vec_mxfp4_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_mxfp4_q8_1_f32_len[3] =  {mul_mat_vec_mxfp4_q8_1_f32_len,  mul_mat_vec_mxfp4_q8_1_f32_subgroup_len, mul_mat_vec_mxfp4_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_id_mxfp4_q8_1_f32_data[3] = {mul_mat_vec_id_mxfp4_q8_1_f32_data, mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_data, mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_mxfp4_q8_1_f32_len[3] =  {mul_mat_vec_id_mxfp4_q8_1_f32_len,  mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_len, mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_no_shmem_len};
const void * arr_dmmv_mxfp4_f16_f32_ocp_data[3] = {mul_mat_vec_mxfp4_f16_f32_ocp_data, mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_data, mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_mxfp4_f16_f32_ocp_len[3] =  {mul_mat_vec_mxfp4_f16_f32_ocp_len,  mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_len, mul_mat_vec_mxfp4_f16_f32_ocp_subgroup_no_shmem_len};
const void * arr_dmmv_nvfp4_f16_f32_ocp_data[3] = {mul_mat_vec_nvfp4_f16_f32_ocp_data, mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_data, mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_nvfp4_f16_f32_ocp_len[3] =  {mul_mat_vec_nvfp4_f16_f32_ocp_len,  mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_len, mul_mat_vec_nvfp4_f16_f32_ocp_subgroup_no_shmem_len};
const void * arr_dmmv_mxfp4_f32_f32_ocp_data[3] = {mul_mat_vec_mxfp4_f32_f32_ocp_data, mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_data, mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_mxfp4_f32_f32_ocp_len[3] =  {mul_mat_vec_mxfp4_f32_f32_ocp_len,  mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_len, mul_mat_vec_mxfp4_f32_f32_ocp_subgroup_no_shmem_len};
const void * arr_dmmv_nvfp4_f32_f32_ocp_data[3] = {mul_mat_vec_nvfp4_f32_f32_ocp_data, mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_data, mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_nvfp4_f32_f32_ocp_len[3] =  {mul_mat_vec_nvfp4_f32_f32_ocp_len,  mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_len, mul_mat_vec_nvfp4_f32_f32_ocp_subgroup_no_shmem_len};
const void * arr_dmmv_id_mxfp4_f32_f32_ocp_data[3] = {mul_mat_vec_id_mxfp4_f32_f32_ocp_data, mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_data, mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_mxfp4_f32_f32_ocp_len[3] =  {mul_mat_vec_id_mxfp4_f32_f32_ocp_len,  mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_len, mul_mat_vec_id_mxfp4_f32_f32_ocp_subgroup_no_shmem_len};
const void * arr_dmmv_id_nvfp4_f32_f32_ocp_data[3] = {mul_mat_vec_id_nvfp4_f32_f32_ocp_data, mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_data, mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_no_shmem_data};
const uint64_t arr_dmmv_id_nvfp4_f32_f32_ocp_len[3] =  {mul_mat_vec_id_nvfp4_f32_f32_ocp_len,  mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_len, mul_mat_vec_id_nvfp4_f32_f32_ocp_subgroup_no_shmem_len};

const uint64_t mul_mat_vec_id_iq1_m_f32_f32_len = 44060;
const unsigned char mul_mat_vec_id_iq1_m_f32_f32_data[] = "mul_mat_vec_id_iq1_m_f32_f32";

const uint64_t mul_mat_vec_id_iq1_m_f32_f32_subgroup_len = 44132;
const unsigned char mul_mat_vec_id_iq1_m_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq1_m_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq1_m_f32_f32_subgroup_no_shmem_len = 42544;
const unsigned char mul_mat_vec_id_iq1_m_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq1_m_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_m_f16_f32_len = 43908;
const unsigned char mul_mat_vec_iq1_m_f16_f32_data[] = "mul_mat_vec_iq1_m_f16_f32";

const uint64_t mul_mat_vec_iq1_m_f16_f32_subgroup_len = 44036;
const unsigned char mul_mat_vec_iq1_m_f16_f32_subgroup_data[] = "mul_mat_vec_iq1_m_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq1_m_f16_f32_subgroup_no_shmem_len = 42400;
const unsigned char mul_mat_vec_iq1_m_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_m_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_m_f32_f32_len = 43624;
const unsigned char mul_mat_vec_iq1_m_f32_f32_data[] = "mul_mat_vec_iq1_m_f32_f32";

const uint64_t mul_mat_vec_iq1_m_f32_f32_subgroup_len = 43752;
const unsigned char mul_mat_vec_iq1_m_f32_f32_subgroup_data[] = "mul_mat_vec_iq1_m_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq1_m_f32_f32_subgroup_no_shmem_len = 42116;
const unsigned char mul_mat_vec_iq1_m_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_m_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq1_s_f32_f32_len = 36048;
const unsigned char mul_mat_vec_id_iq1_s_f32_f32_data[] = "mul_mat_vec_id_iq1_s_f32_f32";

const uint64_t mul_mat_vec_id_iq1_s_f32_f32_subgroup_len = 36120;
const unsigned char mul_mat_vec_id_iq1_s_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq1_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq1_s_f32_f32_subgroup_no_shmem_len = 34532;
const unsigned char mul_mat_vec_id_iq1_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq1_s_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_s_f16_f32_len = 35692;
const unsigned char mul_mat_vec_iq1_s_f16_f32_data[] = "mul_mat_vec_iq1_s_f16_f32";

const uint64_t mul_mat_vec_iq1_s_f16_f32_subgroup_len = 35820;
const unsigned char mul_mat_vec_iq1_s_f16_f32_subgroup_data[] = "mul_mat_vec_iq1_s_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq1_s_f16_f32_subgroup_no_shmem_len = 34184;
const unsigned char mul_mat_vec_iq1_s_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_s_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_s_f32_f32_len = 35612;
const unsigned char mul_mat_vec_iq1_s_f32_f32_data[] = "mul_mat_vec_iq1_s_f32_f32";

const uint64_t mul_mat_vec_iq1_s_f32_f32_subgroup_len = 35740;
const unsigned char mul_mat_vec_iq1_s_f32_f32_subgroup_data[] = "mul_mat_vec_iq1_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq1_s_f32_f32_subgroup_no_shmem_len = 34104;
const unsigned char mul_mat_vec_iq1_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_s_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq2_s_f32_f32_len = 45744;
const unsigned char mul_mat_vec_id_iq2_s_f32_f32_data[] = "mul_mat_vec_id_iq2_s_f32_f32";

const uint64_t mul_mat_vec_id_iq2_s_f32_f32_subgroup_len = 45832;
const unsigned char mul_mat_vec_id_iq2_s_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq2_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq2_s_f32_f32_subgroup_no_shmem_len = 44244;
const unsigned char mul_mat_vec_id_iq2_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq2_s_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_s_f16_f32_len = 45404;
const unsigned char mul_mat_vec_iq2_s_f16_f32_data[] = "mul_mat_vec_iq2_s_f16_f32";

const uint64_t mul_mat_vec_iq2_s_f16_f32_subgroup_len = 45548;
const unsigned char mul_mat_vec_iq2_s_f16_f32_subgroup_data[] = "mul_mat_vec_iq2_s_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq2_s_f16_f32_subgroup_no_shmem_len = 43912;
const unsigned char mul_mat_vec_iq2_s_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_s_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_s_f32_f32_len = 45324;
const unsigned char mul_mat_vec_iq2_s_f32_f32_data[] = "mul_mat_vec_iq2_s_f32_f32";

const uint64_t mul_mat_vec_iq2_s_f32_f32_subgroup_len = 45468;
const unsigned char mul_mat_vec_iq2_s_f32_f32_subgroup_data[] = "mul_mat_vec_iq2_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq2_s_f32_f32_subgroup_no_shmem_len = 43832;
const unsigned char mul_mat_vec_iq2_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_s_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq2_xs_f32_f32_len = 36960;
const unsigned char mul_mat_vec_id_iq2_xs_f32_f32_data[] = "mul_mat_vec_id_iq2_xs_f32_f32";

const uint64_t mul_mat_vec_id_iq2_xs_f32_f32_subgroup_len = 37032;
const unsigned char mul_mat_vec_id_iq2_xs_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq2_xs_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq2_xs_f32_f32_subgroup_no_shmem_len = 35444;
const unsigned char mul_mat_vec_id_iq2_xs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq2_xs_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_xs_f16_f32_len = 36700;
const unsigned char mul_mat_vec_iq2_xs_f16_f32_data[] = "mul_mat_vec_iq2_xs_f16_f32";

const uint64_t mul_mat_vec_iq2_xs_f16_f32_subgroup_len = 36828;
const unsigned char mul_mat_vec_iq2_xs_f16_f32_subgroup_data[] = "mul_mat_vec_iq2_xs_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq2_xs_f16_f32_subgroup_no_shmem_len = 35192;
const unsigned char mul_mat_vec_iq2_xs_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_xs_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_xs_f32_f32_len = 36556;
const unsigned char mul_mat_vec_iq2_xs_f32_f32_data[] = "mul_mat_vec_iq2_xs_f32_f32";

const uint64_t mul_mat_vec_iq2_xs_f32_f32_subgroup_len = 36684;
const unsigned char mul_mat_vec_iq2_xs_f32_f32_subgroup_data[] = "mul_mat_vec_iq2_xs_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq2_xs_f32_f32_subgroup_no_shmem_len = 35048;
const unsigned char mul_mat_vec_iq2_xs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_xs_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq2_xxs_f32_f32_len = 26352;
const unsigned char mul_mat_vec_id_iq2_xxs_f32_f32_data[] = "mul_mat_vec_id_iq2_xxs_f32_f32";

const uint64_t mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_len = 26424;
const unsigned char mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq2_xxs_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_no_shmem_len = 24836;
const unsigned char mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq2_xxs_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_xxs_f16_f32_len = 26012;
const unsigned char mul_mat_vec_iq2_xxs_f16_f32_data[] = "mul_mat_vec_iq2_xxs_f16_f32";

const uint64_t mul_mat_vec_iq2_xxs_f16_f32_subgroup_len = 26140;
const unsigned char mul_mat_vec_iq2_xxs_f16_f32_subgroup_data[] = "mul_mat_vec_iq2_xxs_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq2_xxs_f16_f32_subgroup_no_shmem_len = 24504;
const unsigned char mul_mat_vec_iq2_xxs_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_xxs_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq2_xxs_f32_f32_len = 25932;
const unsigned char mul_mat_vec_iq2_xxs_f32_f32_data[] = "mul_mat_vec_iq2_xxs_f32_f32";

const uint64_t mul_mat_vec_iq2_xxs_f32_f32_subgroup_len = 26060;
const unsigned char mul_mat_vec_iq2_xxs_f32_f32_subgroup_data[] = "mul_mat_vec_iq2_xxs_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq2_xxs_f32_f32_subgroup_no_shmem_len = 24424;
const unsigned char mul_mat_vec_iq2_xxs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq2_xxs_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq3_s_f32_f32_len = 30204;
const unsigned char mul_mat_vec_id_iq3_s_f32_f32_data[] = "mul_mat_vec_id_iq3_s_f32_f32";

const uint64_t mul_mat_vec_id_iq3_s_f32_f32_subgroup_len = 30292;
const unsigned char mul_mat_vec_id_iq3_s_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq3_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq3_s_f32_f32_subgroup_no_shmem_len = 28704;
const unsigned char mul_mat_vec_id_iq3_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq3_s_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq3_s_f16_f32_len = 29864;
const unsigned char mul_mat_vec_iq3_s_f16_f32_data[] = "mul_mat_vec_iq3_s_f16_f32";

const uint64_t mul_mat_vec_iq3_s_f16_f32_subgroup_len = 30008;
const unsigned char mul_mat_vec_iq3_s_f16_f32_subgroup_data[] = "mul_mat_vec_iq3_s_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq3_s_f16_f32_subgroup_no_shmem_len = 28372;
const unsigned char mul_mat_vec_iq3_s_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq3_s_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq3_s_f32_f32_len = 29784;
const unsigned char mul_mat_vec_iq3_s_f32_f32_data[] = "mul_mat_vec_iq3_s_f32_f32";

const uint64_t mul_mat_vec_iq3_s_f32_f32_subgroup_len = 29928;
const unsigned char mul_mat_vec_iq3_s_f32_f32_subgroup_data[] = "mul_mat_vec_iq3_s_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq3_s_f32_f32_subgroup_no_shmem_len = 28292;
const unsigned char mul_mat_vec_iq3_s_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq3_s_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq3_xxs_f32_f32_len = 24320;
const unsigned char mul_mat_vec_id_iq3_xxs_f32_f32_data[] = "mul_mat_vec_id_iq3_xxs_f32_f32";

const uint64_t mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_len = 24408;
const unsigned char mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq3_xxs_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_no_shmem_len = 22820;
const unsigned char mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq3_xxs_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq3_xxs_f16_f32_len = 23980;
const unsigned char mul_mat_vec_iq3_xxs_f16_f32_data[] = "mul_mat_vec_iq3_xxs_f16_f32";

const uint64_t mul_mat_vec_iq3_xxs_f16_f32_subgroup_len = 24124;
const unsigned char mul_mat_vec_iq3_xxs_f16_f32_subgroup_data[] = "mul_mat_vec_iq3_xxs_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq3_xxs_f16_f32_subgroup_no_shmem_len = 22488;
const unsigned char mul_mat_vec_iq3_xxs_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq3_xxs_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq3_xxs_f32_f32_len = 23900;
const unsigned char mul_mat_vec_iq3_xxs_f32_f32_data[] = "mul_mat_vec_iq3_xxs_f32_f32";

const uint64_t mul_mat_vec_iq3_xxs_f32_f32_subgroup_len = 24044;
const unsigned char mul_mat_vec_iq3_xxs_f32_f32_subgroup_data[] = "mul_mat_vec_iq3_xxs_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq3_xxs_f32_f32_subgroup_no_shmem_len = 22408;
const unsigned char mul_mat_vec_iq3_xxs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq3_xxs_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq4_xs_f32_f32_len = 17904;
const unsigned char mul_mat_vec_id_iq4_xs_f32_f32_data[] = "mul_mat_vec_id_iq4_xs_f32_f32";

const uint64_t mul_mat_vec_id_iq4_xs_f32_f32_subgroup_len = 17992;
const unsigned char mul_mat_vec_id_iq4_xs_f32_f32_subgroup_data[] = "mul_mat_vec_id_iq4_xs_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_iq4_xs_f32_f32_subgroup_no_shmem_len = 16420;
const unsigned char mul_mat_vec_id_iq4_xs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq4_xs_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq4_xs_f16_f32_len = 17580;
const unsigned char mul_mat_vec_iq4_xs_f16_f32_data[] = "mul_mat_vec_iq4_xs_f16_f32";

const uint64_t mul_mat_vec_iq4_xs_f16_f32_subgroup_len = 17724;
const unsigned char mul_mat_vec_iq4_xs_f16_f32_subgroup_data[] = "mul_mat_vec_iq4_xs_f16_f32_subgroup";

const uint64_t mul_mat_vec_iq4_xs_f16_f32_subgroup_no_shmem_len = 16104;
const unsigned char mul_mat_vec_iq4_xs_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq4_xs_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq4_xs_f32_f32_len = 17500;
const unsigned char mul_mat_vec_iq4_xs_f32_f32_data[] = "mul_mat_vec_iq4_xs_f32_f32";

const uint64_t mul_mat_vec_iq4_xs_f32_f32_subgroup_len = 17644;
const unsigned char mul_mat_vec_iq4_xs_f32_f32_subgroup_data[] = "mul_mat_vec_iq4_xs_f32_f32_subgroup";

const uint64_t mul_mat_vec_iq4_xs_f32_f32_subgroup_no_shmem_len = 16024;
const unsigned char mul_mat_vec_iq4_xs_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq4_xs_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_nc_f16_f32_len = 6880;
const unsigned char mul_mat_vec_nc_f16_f32_data[] = "mul_mat_vec_nc_f16_f32";


const uint64_t mul_mat_vec_p021_f16_f32_len = 6852;
const unsigned char mul_mat_vec_p021_f16_f32_data[] = "mul_mat_vec_p021_f16_f32";

const uint64_t mul_mat_vec_p021_f16_f32_subgroup_add_len = 6480;
const unsigned char mul_mat_vec_p021_f16_f32_subgroup_add_data[] = "mul_mat_vec_p021_f16_f32_subgroup_add";


const uint64_t mul_mat_vec_id_q2_k_f32_f32_len = 32404;
const unsigned char mul_mat_vec_id_q2_k_f32_f32_data[] = "mul_mat_vec_id_q2_k_f32_f32";

const uint64_t mul_mat_vec_id_q2_k_f32_f32_subgroup_len = 32476;
const unsigned char mul_mat_vec_id_q2_k_f32_f32_subgroup_data[] = "mul_mat_vec_id_q2_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q2_k_f32_f32_subgroup_no_shmem_len = 30936;
const unsigned char mul_mat_vec_id_q2_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q2_k_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_k_f16_f32_len = 32536;
const unsigned char mul_mat_vec_q2_k_f16_f32_data[] = "mul_mat_vec_q2_k_f16_f32";

const uint64_t mul_mat_vec_q2_k_f16_f32_subgroup_len = 32664;
const unsigned char mul_mat_vec_q2_k_f16_f32_subgroup_data[] = "mul_mat_vec_q2_k_f16_f32_subgroup";

const uint64_t mul_mat_vec_q2_k_f16_f32_subgroup_no_shmem_len = 31076;
const unsigned char mul_mat_vec_q2_k_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_k_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_k_f32_f32_len = 32040;
const unsigned char mul_mat_vec_q2_k_f32_f32_data[] = "mul_mat_vec_q2_k_f32_f32";

const uint64_t mul_mat_vec_q2_k_f32_f32_subgroup_len = 32168;
const unsigned char mul_mat_vec_q2_k_f32_f32_subgroup_data[] = "mul_mat_vec_q2_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_q2_k_f32_f32_subgroup_no_shmem_len = 30580;
const unsigned char mul_mat_vec_q2_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_k_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_q3_k_f32_f32_len = 34912;
const unsigned char mul_mat_vec_id_q3_k_f32_f32_data[] = "mul_mat_vec_id_q3_k_f32_f32";

const uint64_t mul_mat_vec_id_q3_k_f32_f32_subgroup_len = 34984;
const unsigned char mul_mat_vec_id_q3_k_f32_f32_subgroup_data[] = "mul_mat_vec_id_q3_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q3_k_f32_f32_subgroup_no_shmem_len = 33444;
const unsigned char mul_mat_vec_id_q3_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q3_k_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q3_k_f16_f32_len = 35060;
const unsigned char mul_mat_vec_q3_k_f16_f32_data[] = "mul_mat_vec_q3_k_f16_f32";

const uint64_t mul_mat_vec_q3_k_f16_f32_subgroup_len = 35188;
const unsigned char mul_mat_vec_q3_k_f16_f32_subgroup_data[] = "mul_mat_vec_q3_k_f16_f32_subgroup";

const uint64_t mul_mat_vec_q3_k_f16_f32_subgroup_no_shmem_len = 33600;
const unsigned char mul_mat_vec_q3_k_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q3_k_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q3_k_f32_f32_len = 34532;
const unsigned char mul_mat_vec_q3_k_f32_f32_data[] = "mul_mat_vec_q3_k_f32_f32";

const uint64_t mul_mat_vec_q3_k_f32_f32_subgroup_len = 34660;
const unsigned char mul_mat_vec_q3_k_f32_f32_subgroup_data[] = "mul_mat_vec_q3_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_q3_k_f32_f32_subgroup_no_shmem_len = 33072;
const unsigned char mul_mat_vec_q3_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q3_k_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_q4_k_f32_f32_len = 19348;
const unsigned char mul_mat_vec_id_q4_k_f32_f32_data[] = "mul_mat_vec_id_q4_k_f32_f32";

const uint64_t mul_mat_vec_id_q4_k_f32_f32_subgroup_len = 19420;
const unsigned char mul_mat_vec_id_q4_k_f32_f32_subgroup_data[] = "mul_mat_vec_id_q4_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_k_f32_f32_subgroup_no_shmem_len = 17816;
const unsigned char mul_mat_vec_id_q4_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_k_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_k_f16_f32_len = 19072;
const unsigned char mul_mat_vec_q4_k_f16_f32_data[] = "mul_mat_vec_q4_k_f16_f32";

const uint64_t mul_mat_vec_q4_k_f16_f32_subgroup_len = 19200;
const unsigned char mul_mat_vec_q4_k_f16_f32_subgroup_data[] = "mul_mat_vec_q4_k_f16_f32_subgroup";

const uint64_t mul_mat_vec_q4_k_f16_f32_subgroup_no_shmem_len = 17548;
const unsigned char mul_mat_vec_q4_k_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_k_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_k_f32_f32_len = 18928;
const unsigned char mul_mat_vec_q4_k_f32_f32_data[] = "mul_mat_vec_q4_k_f32_f32";

const uint64_t mul_mat_vec_q4_k_f32_f32_subgroup_len = 19056;
const unsigned char mul_mat_vec_q4_k_f32_f32_subgroup_data[] = "mul_mat_vec_q4_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_q4_k_f32_f32_subgroup_no_shmem_len = 17404;
const unsigned char mul_mat_vec_q4_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_k_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_q5_k_f32_f32_len = 20852;
const unsigned char mul_mat_vec_id_q5_k_f32_f32_data[] = "mul_mat_vec_id_q5_k_f32_f32";

const uint64_t mul_mat_vec_id_q5_k_f32_f32_subgroup_len = 20940;
const unsigned char mul_mat_vec_id_q5_k_f32_f32_subgroup_data[] = "mul_mat_vec_id_q5_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_k_f32_f32_subgroup_no_shmem_len = 19336;
const unsigned char mul_mat_vec_id_q5_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_k_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_k_f16_f32_len = 20672;
const unsigned char mul_mat_vec_q5_k_f16_f32_data[] = "mul_mat_vec_q5_k_f16_f32";

const uint64_t mul_mat_vec_q5_k_f16_f32_subgroup_len = 20816;
const unsigned char mul_mat_vec_q5_k_f16_f32_subgroup_data[] = "mul_mat_vec_q5_k_f16_f32_subgroup";

const uint64_t mul_mat_vec_q5_k_f16_f32_subgroup_no_shmem_len = 19164;
const unsigned char mul_mat_vec_q5_k_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_k_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_k_f32_f32_len = 20432;
const unsigned char mul_mat_vec_q5_k_f32_f32_data[] = "mul_mat_vec_q5_k_f32_f32";

const uint64_t mul_mat_vec_q5_k_f32_f32_subgroup_len = 20576;
const unsigned char mul_mat_vec_q5_k_f32_f32_subgroup_data[] = "mul_mat_vec_q5_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_q5_k_f32_f32_subgroup_no_shmem_len = 18924;
const unsigned char mul_mat_vec_q5_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_k_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_q6_k_f32_f32_len = 27220;
const unsigned char mul_mat_vec_id_q6_k_f32_f32_data[] = "mul_mat_vec_id_q6_k_f32_f32";

const uint64_t mul_mat_vec_id_q6_k_f32_f32_subgroup_len = 27308;
const unsigned char mul_mat_vec_id_q6_k_f32_f32_subgroup_data[] = "mul_mat_vec_id_q6_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_q6_k_f32_f32_subgroup_no_shmem_len = 25768;
const unsigned char mul_mat_vec_id_q6_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q6_k_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q6_k_f16_f32_len = 27128;
const unsigned char mul_mat_vec_q6_k_f16_f32_data[] = "mul_mat_vec_q6_k_f16_f32";

const uint64_t mul_mat_vec_q6_k_f16_f32_subgroup_len = 27272;
const unsigned char mul_mat_vec_q6_k_f16_f32_subgroup_data[] = "mul_mat_vec_q6_k_f16_f32_subgroup";

const uint64_t mul_mat_vec_q6_k_f16_f32_subgroup_no_shmem_len = 25684;
const unsigned char mul_mat_vec_q6_k_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q6_k_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q6_k_f32_f32_len = 26856;
const unsigned char mul_mat_vec_q6_k_f32_f32_data[] = "mul_mat_vec_q6_k_f32_f32";

const uint64_t mul_mat_vec_q6_k_f32_f32_subgroup_len = 27000;
const unsigned char mul_mat_vec_q6_k_f32_f32_subgroup_data[] = "mul_mat_vec_q6_k_f32_f32_subgroup";

const uint64_t mul_mat_vec_q6_k_f32_f32_subgroup_no_shmem_len = 25412;
const unsigned char mul_mat_vec_q6_k_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q6_k_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_tq1_0_f32_f32_len = 21772;
const unsigned char mul_mat_vec_id_tq1_0_f32_f32_data[] = "mul_mat_vec_id_tq1_0_f32_f32";

const uint64_t mul_mat_vec_id_tq1_0_f32_f32_subgroup_len = 21844;
const unsigned char mul_mat_vec_id_tq1_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_tq1_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_tq1_0_f32_f32_subgroup_no_shmem_len = 20240;
const unsigned char mul_mat_vec_id_tq1_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_tq1_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_tq1_0_f16_f32_len = 21840;
const unsigned char mul_mat_vec_tq1_0_f16_f32_data[] = "mul_mat_vec_tq1_0_f16_f32";

const uint64_t mul_mat_vec_tq1_0_f16_f32_subgroup_len = 21968;
const unsigned char mul_mat_vec_tq1_0_f16_f32_subgroup_data[] = "mul_mat_vec_tq1_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_tq1_0_f16_f32_subgroup_no_shmem_len = 20316;
const unsigned char mul_mat_vec_tq1_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_tq1_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_tq1_0_f32_f32_len = 21392;
const unsigned char mul_mat_vec_tq1_0_f32_f32_data[] = "mul_mat_vec_tq1_0_f32_f32";

const uint64_t mul_mat_vec_tq1_0_f32_f32_subgroup_len = 21520;
const unsigned char mul_mat_vec_tq1_0_f32_f32_subgroup_data[] = "mul_mat_vec_tq1_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_tq1_0_f32_f32_subgroup_no_shmem_len = 19868;
const unsigned char mul_mat_vec_tq1_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_tq1_0_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_tq2_0_f32_f32_len = 17524;
const unsigned char mul_mat_vec_id_tq2_0_f32_f32_data[] = "mul_mat_vec_id_tq2_0_f32_f32";

const uint64_t mul_mat_vec_id_tq2_0_f32_f32_subgroup_len = 17612;
const unsigned char mul_mat_vec_id_tq2_0_f32_f32_subgroup_data[] = "mul_mat_vec_id_tq2_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_id_tq2_0_f32_f32_subgroup_no_shmem_len = 16008;
const unsigned char mul_mat_vec_id_tq2_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_tq2_0_f32_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_tq2_0_f16_f32_len = 17376;
const unsigned char mul_mat_vec_tq2_0_f16_f32_data[] = "mul_mat_vec_tq2_0_f16_f32";

const uint64_t mul_mat_vec_tq2_0_f16_f32_subgroup_len = 17520;
const unsigned char mul_mat_vec_tq2_0_f16_f32_subgroup_data[] = "mul_mat_vec_tq2_0_f16_f32_subgroup";

const uint64_t mul_mat_vec_tq2_0_f16_f32_subgroup_no_shmem_len = 15868;
const unsigned char mul_mat_vec_tq2_0_f16_f32_subgroup_no_shmem_data[] = "mul_mat_vec_tq2_0_f16_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_tq2_0_f32_f32_len = 17104;
const unsigned char mul_mat_vec_tq2_0_f32_f32_data[] = "mul_mat_vec_tq2_0_f32_f32";

const uint64_t mul_mat_vec_tq2_0_f32_f32_subgroup_len = 17248;
const unsigned char mul_mat_vec_tq2_0_f32_f32_subgroup_data[] = "mul_mat_vec_tq2_0_f32_f32_subgroup";

const uint64_t mul_mat_vec_tq2_0_f32_f32_subgroup_no_shmem_len = 15596;
const unsigned char mul_mat_vec_tq2_0_f32_f32_subgroup_no_shmem_data[] = "mul_mat_vec_tq2_0_f32_f32_subgroup_no_shmem";


const uint64_t mul_mat_vec_id_iq1_m_q8_1_f32_len = 91244;
const unsigned char mul_mat_vec_id_iq1_m_q8_1_f32_data[] = "mul_mat_vec_id_iq1_m_q8_1_f32";

const uint64_t mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_len = 91316;
const unsigned char mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_iq1_m_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_no_shmem_len = 89760;
const unsigned char mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq1_m_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_iq1_s_q8_1_f32_len = 79240;
const unsigned char mul_mat_vec_id_iq1_s_q8_1_f32_data[] = "mul_mat_vec_id_iq1_s_q8_1_f32";

const uint64_t mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_len = 79312;
const unsigned char mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_iq1_s_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_no_shmem_len = 77756;
const unsigned char mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq1_s_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_iq4_xs_q8_1_f32_len = 56936;
const unsigned char mul_mat_vec_id_iq4_xs_q8_1_f32_data[] = "mul_mat_vec_id_iq4_xs_q8_1_f32";

const uint64_t mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_len = 57008;
const unsigned char mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_no_shmem_len = 55452;
const unsigned char mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_iq4_xs_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_mxfp4_q8_1_f32_len = 31936;
const unsigned char mul_mat_vec_id_mxfp4_q8_1_f32_data[] = "mul_mat_vec_id_mxfp4_q8_1_f32";

const uint64_t mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_len = 32008;
const unsigned char mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_mxfp4_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_no_shmem_len = 30452;
const unsigned char mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_mxfp4_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q2_0_q8_1_f32_len = 31252;
const unsigned char mul_mat_vec_id_q2_0_q8_1_f32_data[] = "mul_mat_vec_id_q2_0_q8_1_f32";

const uint64_t mul_mat_vec_id_q2_0_q8_1_f32_subgroup_len = 31324;
const unsigned char mul_mat_vec_id_q2_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q2_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q2_0_q8_1_f32_subgroup_no_shmem_len = 29752;
const unsigned char mul_mat_vec_id_q2_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q2_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q2_k_q8_1_f32_len = 32596;
const unsigned char mul_mat_vec_id_q2_k_q8_1_f32_data[] = "mul_mat_vec_id_q2_k_q8_1_f32";

const uint64_t mul_mat_vec_id_q2_k_q8_1_f32_subgroup_len = 32668;
const unsigned char mul_mat_vec_id_q2_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q2_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q2_k_q8_1_f32_subgroup_no_shmem_len = 31096;
const unsigned char mul_mat_vec_id_q2_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q2_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q3_k_q8_1_f32_len = 49348;
const unsigned char mul_mat_vec_id_q3_k_q8_1_f32_data[] = "mul_mat_vec_id_q3_k_q8_1_f32";

const uint64_t mul_mat_vec_id_q3_k_q8_1_f32_subgroup_len = 49420;
const unsigned char mul_mat_vec_id_q3_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q3_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q3_k_q8_1_f32_subgroup_no_shmem_len = 47848;
const unsigned char mul_mat_vec_id_q3_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q3_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q4_0_q8_1_f32_len = 23772;
const unsigned char mul_mat_vec_id_q4_0_q8_1_f32_data[] = "mul_mat_vec_id_q4_0_q8_1_f32";

const uint64_t mul_mat_vec_id_q4_0_q8_1_f32_subgroup_len = 23860;
const unsigned char mul_mat_vec_id_q4_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q4_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_0_q8_1_f32_subgroup_no_shmem_len = 22288;
const unsigned char mul_mat_vec_id_q4_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q4_1_q8_1_f32_len = 22916;
const unsigned char mul_mat_vec_id_q4_1_q8_1_f32_data[] = "mul_mat_vec_id_q4_1_q8_1_f32";

const uint64_t mul_mat_vec_id_q4_1_q8_1_f32_subgroup_len = 23004;
const unsigned char mul_mat_vec_id_q4_1_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q4_1_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_1_q8_1_f32_subgroup_no_shmem_len = 21432;
const unsigned char mul_mat_vec_id_q4_1_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_1_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q4_k_q8_1_f32_len = 38780;
const unsigned char mul_mat_vec_id_q4_k_q8_1_f32_data[] = "mul_mat_vec_id_q4_k_q8_1_f32";

const uint64_t mul_mat_vec_id_q4_k_q8_1_f32_subgroup_len = 38852;
const unsigned char mul_mat_vec_id_q4_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q4_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q4_k_q8_1_f32_subgroup_no_shmem_len = 37280;
const unsigned char mul_mat_vec_id_q4_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q4_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q5_0_q8_1_f32_len = 27180;
const unsigned char mul_mat_vec_id_q5_0_q8_1_f32_data[] = "mul_mat_vec_id_q5_0_q8_1_f32";

const uint64_t mul_mat_vec_id_q5_0_q8_1_f32_subgroup_len = 27268;
const unsigned char mul_mat_vec_id_q5_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q5_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_0_q8_1_f32_subgroup_no_shmem_len = 25696;
const unsigned char mul_mat_vec_id_q5_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q5_1_q8_1_f32_len = 26596;
const unsigned char mul_mat_vec_id_q5_1_q8_1_f32_data[] = "mul_mat_vec_id_q5_1_q8_1_f32";

const uint64_t mul_mat_vec_id_q5_1_q8_1_f32_subgroup_len = 26684;
const unsigned char mul_mat_vec_id_q5_1_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q5_1_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_1_q8_1_f32_subgroup_no_shmem_len = 25112;
const unsigned char mul_mat_vec_id_q5_1_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_1_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q5_k_q8_1_f32_len = 43428;
const unsigned char mul_mat_vec_id_q5_k_q8_1_f32_data[] = "mul_mat_vec_id_q5_k_q8_1_f32";

const uint64_t mul_mat_vec_id_q5_k_q8_1_f32_subgroup_len = 43500;
const unsigned char mul_mat_vec_id_q5_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q5_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q5_k_q8_1_f32_subgroup_no_shmem_len = 41928;
const unsigned char mul_mat_vec_id_q5_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q5_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q6_k_q8_1_f32_len = 46404;
const unsigned char mul_mat_vec_id_q6_k_q8_1_f32_data[] = "mul_mat_vec_id_q6_k_q8_1_f32";

const uint64_t mul_mat_vec_id_q6_k_q8_1_f32_subgroup_len = 46476;
const unsigned char mul_mat_vec_id_q6_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q6_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q6_k_q8_1_f32_subgroup_no_shmem_len = 44904;
const unsigned char mul_mat_vec_id_q6_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q6_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_id_q8_0_q8_1_f32_len = 24220;
const unsigned char mul_mat_vec_id_q8_0_q8_1_f32_data[] = "mul_mat_vec_id_q8_0_q8_1_f32";

const uint64_t mul_mat_vec_id_q8_0_q8_1_f32_subgroup_len = 24308;
const unsigned char mul_mat_vec_id_q8_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_id_q8_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_id_q8_0_q8_1_f32_subgroup_no_shmem_len = 22736;
const unsigned char mul_mat_vec_id_q8_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_id_q8_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_m_q8_1_f32_len = 90864;
const unsigned char mul_mat_vec_iq1_m_q8_1_f32_data[] = "mul_mat_vec_iq1_m_q8_1_f32";

const uint64_t mul_mat_vec_iq1_m_q8_1_f32_subgroup_len = 90992;
const unsigned char mul_mat_vec_iq1_m_q8_1_f32_subgroup_data[] = "mul_mat_vec_iq1_m_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_iq1_m_q8_1_f32_subgroup_no_shmem_len = 89388;
const unsigned char mul_mat_vec_iq1_m_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_m_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq1_s_q8_1_f32_len = 78860;
const unsigned char mul_mat_vec_iq1_s_q8_1_f32_data[] = "mul_mat_vec_iq1_s_q8_1_f32";

const uint64_t mul_mat_vec_iq1_s_q8_1_f32_subgroup_len = 78988;
const unsigned char mul_mat_vec_iq1_s_q8_1_f32_subgroup_data[] = "mul_mat_vec_iq1_s_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_iq1_s_q8_1_f32_subgroup_no_shmem_len = 77384;
const unsigned char mul_mat_vec_iq1_s_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq1_s_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_iq4_xs_q8_1_f32_len = 56588;
const unsigned char mul_mat_vec_iq4_xs_q8_1_f32_data[] = "mul_mat_vec_iq4_xs_q8_1_f32";

const uint64_t mul_mat_vec_iq4_xs_q8_1_f32_subgroup_len = 56716;
const unsigned char mul_mat_vec_iq4_xs_q8_1_f32_subgroup_data[] = "mul_mat_vec_iq4_xs_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_iq4_xs_q8_1_f32_subgroup_no_shmem_len = 55112;
const unsigned char mul_mat_vec_iq4_xs_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_iq4_xs_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_mxfp4_q8_1_f32_len = 31572;
const unsigned char mul_mat_vec_mxfp4_q8_1_f32_data[] = "mul_mat_vec_mxfp4_q8_1_f32";

const uint64_t mul_mat_vec_mxfp4_q8_1_f32_subgroup_len = 31700;
const unsigned char mul_mat_vec_mxfp4_q8_1_f32_subgroup_data[] = "mul_mat_vec_mxfp4_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_mxfp4_q8_1_f32_subgroup_no_shmem_len = 30096;
const unsigned char mul_mat_vec_mxfp4_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_mxfp4_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_0_q8_1_f32_len = 30888;
const unsigned char mul_mat_vec_q2_0_q8_1_f32_data[] = "mul_mat_vec_q2_0_q8_1_f32";

const uint64_t mul_mat_vec_q2_0_q8_1_f32_subgroup_len = 31016;
const unsigned char mul_mat_vec_q2_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_q2_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q2_0_q8_1_f32_subgroup_no_shmem_len = 29396;
const unsigned char mul_mat_vec_q2_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q2_k_q8_1_f32_len = 32248;
const unsigned char mul_mat_vec_q2_k_q8_1_f32_data[] = "mul_mat_vec_q2_k_q8_1_f32";

const uint64_t mul_mat_vec_q2_k_q8_1_f32_subgroup_len = 32376;
const unsigned char mul_mat_vec_q2_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_q2_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q2_k_q8_1_f32_subgroup_no_shmem_len = 30756;
const unsigned char mul_mat_vec_q2_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q2_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q3_k_q8_1_f32_len = 49000;
const unsigned char mul_mat_vec_q3_k_q8_1_f32_data[] = "mul_mat_vec_q3_k_q8_1_f32";

const uint64_t mul_mat_vec_q3_k_q8_1_f32_subgroup_len = 49128;
const unsigned char mul_mat_vec_q3_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_q3_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q3_k_q8_1_f32_subgroup_no_shmem_len = 47508;
const unsigned char mul_mat_vec_q3_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q3_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_0_q8_1_f32_len = 23408;
const unsigned char mul_mat_vec_q4_0_q8_1_f32_data[] = "mul_mat_vec_q4_0_q8_1_f32";

const uint64_t mul_mat_vec_q4_0_q8_1_f32_subgroup_len = 23552;
const unsigned char mul_mat_vec_q4_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_q4_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q4_0_q8_1_f32_subgroup_no_shmem_len = 21932;
const unsigned char mul_mat_vec_q4_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_1_q8_1_f32_len = 22552;
const unsigned char mul_mat_vec_q4_1_q8_1_f32_data[] = "mul_mat_vec_q4_1_q8_1_f32";

const uint64_t mul_mat_vec_q4_1_q8_1_f32_subgroup_len = 22696;
const unsigned char mul_mat_vec_q4_1_q8_1_f32_subgroup_data[] = "mul_mat_vec_q4_1_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q4_1_q8_1_f32_subgroup_no_shmem_len = 21076;
const unsigned char mul_mat_vec_q4_1_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_1_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q4_k_q8_1_f32_len = 38432;
const unsigned char mul_mat_vec_q4_k_q8_1_f32_data[] = "mul_mat_vec_q4_k_q8_1_f32";

const uint64_t mul_mat_vec_q4_k_q8_1_f32_subgroup_len = 38560;
const unsigned char mul_mat_vec_q4_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_q4_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q4_k_q8_1_f32_subgroup_no_shmem_len = 36940;
const unsigned char mul_mat_vec_q4_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q4_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_0_q8_1_f32_len = 26832;
const unsigned char mul_mat_vec_q5_0_q8_1_f32_data[] = "mul_mat_vec_q5_0_q8_1_f32";

const uint64_t mul_mat_vec_q5_0_q8_1_f32_subgroup_len = 26976;
const unsigned char mul_mat_vec_q5_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_q5_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q5_0_q8_1_f32_subgroup_no_shmem_len = 25356;
const unsigned char mul_mat_vec_q5_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_0_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_1_q8_1_f32_len = 26232;
const unsigned char mul_mat_vec_q5_1_q8_1_f32_data[] = "mul_mat_vec_q5_1_q8_1_f32";

const uint64_t mul_mat_vec_q5_1_q8_1_f32_subgroup_len = 26376;
const unsigned char mul_mat_vec_q5_1_q8_1_f32_subgroup_data[] = "mul_mat_vec_q5_1_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q5_1_q8_1_f32_subgroup_no_shmem_len = 24756;
const unsigned char mul_mat_vec_q5_1_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_1_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q5_k_q8_1_f32_len = 43080;
const unsigned char mul_mat_vec_q5_k_q8_1_f32_data[] = "mul_mat_vec_q5_k_q8_1_f32";

const uint64_t mul_mat_vec_q5_k_q8_1_f32_subgroup_len = 43208;
const unsigned char mul_mat_vec_q5_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_q5_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q5_k_q8_1_f32_subgroup_no_shmem_len = 41588;
const unsigned char mul_mat_vec_q5_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q5_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q6_k_q8_1_f32_len = 46056;
const unsigned char mul_mat_vec_q6_k_q8_1_f32_data[] = "mul_mat_vec_q6_k_q8_1_f32";

const uint64_t mul_mat_vec_q6_k_q8_1_f32_subgroup_len = 46184;
const unsigned char mul_mat_vec_q6_k_q8_1_f32_subgroup_data[] = "mul_mat_vec_q6_k_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q6_k_q8_1_f32_subgroup_no_shmem_len = 44564;
const unsigned char mul_mat_vec_q6_k_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q6_k_q8_1_f32_subgroup_no_shmem";

const uint64_t mul_mat_vec_q8_0_q8_1_f32_len = 23856;
const unsigned char mul_mat_vec_q8_0_q8_1_f32_data[] = "mul_mat_vec_q8_0_q8_1_f32";

const uint64_t mul_mat_vec_q8_0_q8_1_f32_subgroup_len = 24000;
const unsigned char mul_mat_vec_q8_0_q8_1_f32_subgroup_data[] = "mul_mat_vec_q8_0_q8_1_f32_subgroup";

const uint64_t mul_mat_vec_q8_0_q8_1_f32_subgroup_no_shmem_len = 22380;
const unsigned char mul_mat_vec_q8_0_q8_1_f32_subgroup_no_shmem_data[] = "mul_mat_vec_q8_0_q8_1_f32_subgroup_no_shmem";


const uint64_t matmul_bf16_len = 25252;
const unsigned char matmul_bf16_data[] = "matmul_bf16";

const uint64_t matmul_bf16_cm1_len = 24972;
const unsigned char matmul_bf16_cm1_data[] = "matmul_bf16_cm1";

const uint64_t matmul_bf16_f16acc_len = 26092;
const unsigned char matmul_bf16_f16acc_data[] = "matmul_bf16_f16acc";

const uint64_t matmul_bf16_f16acc_cm1_len = 25824;
const unsigned char matmul_bf16_f16acc_cm1_data[] = "matmul_bf16_f16acc_cm1";

const uint64_t matmul_bf16_fp32_len = 25200;
const unsigned char matmul_bf16_fp32_data[] = "matmul_bf16_fp32";

const uint64_t matmul_f16_len = 14796;
const unsigned char matmul_f16_data[] = "matmul_f16";

const uint64_t matmul_f16_cm1_len = 25632;
const unsigned char matmul_f16_cm1_data[] = "matmul_f16_cm1";

const uint64_t matmul_f16_dot2_len = 25888;
const unsigned char matmul_f16_dot2_data[] = "matmul_f16_dot2";

const uint64_t matmul_f16_dot2_f16acc_len = 26508;
const unsigned char matmul_f16_dot2_f16acc_data[] = "matmul_f16_dot2_f16acc";

const uint64_t matmul_f16_f16acc_len = 15004;
const unsigned char matmul_f16_f16acc_data[] = "matmul_f16_f16acc";

const uint64_t matmul_f16_f16acc_cm1_len = 26456;
const unsigned char matmul_f16_f16acc_cm1_data[] = "matmul_f16_f16acc_cm1";

const uint64_t matmul_f16_f32_len = 14924;
const unsigned char matmul_f16_f32_data[] = "matmul_f16_f32";

const uint64_t matmul_f16_f32_cm1_len = 25760;
const unsigned char matmul_f16_f32_cm1_data[] = "matmul_f16_f32_cm1";

const uint64_t matmul_f16_f32_dot2_len = 26016;
const unsigned char matmul_f16_f32_dot2_data[] = "matmul_f16_f32_dot2";

const uint64_t matmul_f16_f32_dot2_f16acc_len = 26636;
const unsigned char matmul_f16_f32_dot2_f16acc_data[] = "matmul_f16_f32_dot2_f16acc";

const uint64_t matmul_f16_f32_f16acc_len = 15132;
const unsigned char matmul_f16_f32_f16acc_data[] = "matmul_f16_f32_f16acc";

const uint64_t matmul_f16_f32_f16acc_cm1_len = 26584;
const unsigned char matmul_f16_f32_f16acc_cm1_data[] = "matmul_f16_f32_f16acc_cm1";

const uint64_t matmul_f16_f32_fp32_len = 14112;
const unsigned char matmul_f16_f32_fp32_data[] = "matmul_f16_f32_fp32";

const uint64_t matmul_f16_fp32_len = 14160;
const unsigned char matmul_f16_fp32_data[] = "matmul_f16_fp32";

const uint64_t matmul_f32_f16_len = 14924;
const unsigned char matmul_f32_f16_data[] = "matmul_f32_f16";

const uint64_t matmul_f32_f16_cm1_len = 25532;
const unsigned char matmul_f32_f16_cm1_data[] = "matmul_f32_f16_cm1";

const uint64_t matmul_f32_f16_dot2_len = 25788;
const unsigned char matmul_f32_f16_dot2_data[] = "matmul_f32_f16_dot2";

const uint64_t matmul_f32_f16_dot2_f16acc_len = 26408;
const unsigned char matmul_f32_f16_dot2_f16acc_data[] = "matmul_f32_f16_dot2_f16acc";

const uint64_t matmul_f32_f16_f16acc_len = 15132;
const unsigned char matmul_f32_f16_f16acc_data[] = "matmul_f32_f16_f16acc";

const uint64_t matmul_f32_f16_f16acc_cm1_len = 26356;
const unsigned char matmul_f32_f16_f16acc_cm1_data[] = "matmul_f32_f16_f16acc_cm1";

const uint64_t matmul_f32_f16_fp32_len = 14112;
const unsigned char matmul_f32_f16_fp32_data[] = "matmul_f32_f16_fp32";

const uint64_t matmul_f32_f32_len = 14948;
const unsigned char matmul_f32_f32_data[] = "matmul_f32_f32";

const uint64_t matmul_f32_f32_cm1_len = 25572;
const unsigned char matmul_f32_f32_cm1_data[] = "matmul_f32_f32_cm1";

const uint64_t matmul_f32_f32_dot2_len = 25828;
const unsigned char matmul_f32_f32_dot2_data[] = "matmul_f32_f32_dot2";

const uint64_t matmul_f32_f32_dot2_f16acc_len = 26448;
const unsigned char matmul_f32_f32_dot2_f16acc_data[] = "matmul_f32_f32_dot2_f16acc";

const uint64_t matmul_f32_f32_f16acc_len = 15156;
const unsigned char matmul_f32_f32_f16acc_data[] = "matmul_f32_f32_f16acc";

const uint64_t matmul_f32_f32_f16acc_cm1_len = 26396;
const unsigned char matmul_f32_f32_f16acc_cm1_data[] = "matmul_f32_f32_f16acc_cm1";

const uint64_t matmul_f32_f32_fp32_len = 13980;
const unsigned char matmul_f32_f32_fp32_data[] = "matmul_f32_f32_fp32";

const uint64_t matmul_id_bf16_len = 29988;
const unsigned char matmul_id_bf16_data[] = "matmul_id_bf16";

const uint64_t matmul_id_bf16_f16acc_len = 30828;
const unsigned char matmul_id_bf16_f16acc_data[] = "matmul_id_bf16_f16acc";

const uint64_t matmul_id_bf16_fp32_len = 29936;
const unsigned char matmul_id_bf16_fp32_data[] = "matmul_id_bf16_fp32";

const uint64_t matmul_id_f16_len = 17948;
const unsigned char matmul_id_f16_data[] = "matmul_id_f16";

const uint64_t matmul_id_f16_dot2_len = 30656;
const unsigned char matmul_id_f16_dot2_data[] = "matmul_id_f16_dot2";

const uint64_t matmul_id_f16_dot2_f16acc_len = 31276;
const unsigned char matmul_id_f16_dot2_f16acc_data[] = "matmul_id_f16_dot2_f16acc";

const uint64_t matmul_id_f16_f16acc_len = 18156;
const unsigned char matmul_id_f16_f16acc_data[] = "matmul_id_f16_f16acc";

const uint64_t matmul_id_f16_f32_len = 18076;
const unsigned char matmul_id_f16_f32_data[] = "matmul_id_f16_f32";

const uint64_t matmul_id_f16_f32_dot2_len = 30784;
const unsigned char matmul_id_f16_f32_dot2_data[] = "matmul_id_f16_f32_dot2";

const uint64_t matmul_id_f16_f32_dot2_f16acc_len = 31404;
const unsigned char matmul_id_f16_f32_dot2_f16acc_data[] = "matmul_id_f16_f32_dot2_f16acc";

const uint64_t matmul_id_f16_f32_f16acc_len = 18284;
const unsigned char matmul_id_f16_f32_f16acc_data[] = "matmul_id_f16_f32_f16acc";

const uint64_t matmul_id_f16_f32_fp32_len = 17264;
const unsigned char matmul_id_f16_f32_fp32_data[] = "matmul_id_f16_f32_fp32";

const uint64_t matmul_id_f16_fp32_len = 17312;
const unsigned char matmul_id_f16_fp32_data[] = "matmul_id_f16_fp32";

const uint64_t matmul_id_f32_f16_len = 18076;
const unsigned char matmul_id_f32_f16_data[] = "matmul_id_f32_f16";

const uint64_t matmul_id_f32_f16_dot2_len = 30556;
const unsigned char matmul_id_f32_f16_dot2_data[] = "matmul_id_f32_f16_dot2";

const uint64_t matmul_id_f32_f16_dot2_f16acc_len = 31176;
const unsigned char matmul_id_f32_f16_dot2_f16acc_data[] = "matmul_id_f32_f16_dot2_f16acc";

const uint64_t matmul_id_f32_f16_f16acc_len = 18284;
const unsigned char matmul_id_f32_f16_f16acc_data[] = "matmul_id_f32_f16_f16acc";

const uint64_t matmul_id_f32_f16_fp32_len = 17264;
const unsigned char matmul_id_f32_f16_fp32_data[] = "matmul_id_f32_f16_fp32";

const uint64_t matmul_id_f32_f32_len = 18100;
const unsigned char matmul_id_f32_f32_data[] = "matmul_id_f32_f32";

const uint64_t matmul_id_f32_f32_dot2_len = 30596;
const unsigned char matmul_id_f32_f32_dot2_data[] = "matmul_id_f32_f32_dot2";

const uint64_t matmul_id_f32_f32_dot2_f16acc_len = 31216;
const unsigned char matmul_id_f32_f32_dot2_f16acc_data[] = "matmul_id_f32_f32_dot2_f16acc";

const uint64_t matmul_id_f32_f32_f16acc_len = 18308;
const unsigned char matmul_id_f32_f32_f16acc_data[] = "matmul_id_f32_f32_f16acc";

const uint64_t matmul_id_f32_f32_fp32_len = 17132;
const unsigned char matmul_id_f32_f32_fp32_data[] = "matmul_id_f32_f32_fp32";

const uint64_t matmul_id_iq1_m_f16_len = 39632;
const unsigned char matmul_id_iq1_m_f16_data[] = "matmul_id_iq1_m_f16";

const uint64_t matmul_id_iq1_m_f16_dot2_len = 52544;
const unsigned char matmul_id_iq1_m_f16_dot2_data[] = "matmul_id_iq1_m_f16_dot2";

const uint64_t matmul_id_iq1_m_f16_dot2_f16acc_len = 53212;
const unsigned char matmul_id_iq1_m_f16_dot2_f16acc_data[] = "matmul_id_iq1_m_f16_dot2_f16acc";

const uint64_t matmul_id_iq1_m_f16_f16acc_len = 39952;
const unsigned char matmul_id_iq1_m_f16_f16acc_data[] = "matmul_id_iq1_m_f16_f16acc";

const uint64_t matmul_id_iq1_m_f16_fp32_len = 39160;
const unsigned char matmul_id_iq1_m_f16_fp32_data[] = "matmul_id_iq1_m_f16_fp32";

const uint64_t matmul_id_iq1_m_f32_len = 39712;
const unsigned char matmul_id_iq1_m_f32_data[] = "matmul_id_iq1_m_f32";

const uint64_t matmul_id_iq1_m_f32_dot2_len = 52640;
const unsigned char matmul_id_iq1_m_f32_dot2_data[] = "matmul_id_iq1_m_f32_dot2";

const uint64_t matmul_id_iq1_m_f32_dot2_f16acc_len = 53308;
const unsigned char matmul_id_iq1_m_f32_dot2_f16acc_data[] = "matmul_id_iq1_m_f32_dot2_f16acc";

const uint64_t matmul_id_iq1_m_f32_f16acc_len = 40032;
const unsigned char matmul_id_iq1_m_f32_f16acc_data[] = "matmul_id_iq1_m_f32_f16acc";

const uint64_t matmul_id_iq1_m_f32_fp32_len = 39052;
const unsigned char matmul_id_iq1_m_f32_fp32_data[] = "matmul_id_iq1_m_f32_fp32";

const uint64_t matmul_id_iq1_s_f16_len = 38952;
const unsigned char matmul_id_iq1_s_f16_data[] = "matmul_id_iq1_s_f16";

const uint64_t matmul_id_iq1_s_f16_dot2_len = 51088;
const unsigned char matmul_id_iq1_s_f16_dot2_data[] = "matmul_id_iq1_s_f16_dot2";

const uint64_t matmul_id_iq1_s_f16_dot2_f16acc_len = 51740;
const unsigned char matmul_id_iq1_s_f16_dot2_f16acc_data[] = "matmul_id_iq1_s_f16_dot2_f16acc";

const uint64_t matmul_id_iq1_s_f16_f16acc_len = 39256;
const unsigned char matmul_id_iq1_s_f16_f16acc_data[] = "matmul_id_iq1_s_f16_f16acc";

const uint64_t matmul_id_iq1_s_f16_fp32_len = 38480;
const unsigned char matmul_id_iq1_s_f16_fp32_data[] = "matmul_id_iq1_s_f16_fp32";

const uint64_t matmul_id_iq1_s_f32_len = 39048;
const unsigned char matmul_id_iq1_s_f32_data[] = "matmul_id_iq1_s_f32";

const uint64_t matmul_id_iq1_s_f32_dot2_len = 51200;
const unsigned char matmul_id_iq1_s_f32_dot2_data[] = "matmul_id_iq1_s_f32_dot2";

const uint64_t matmul_id_iq1_s_f32_dot2_f16acc_len = 51852;
const unsigned char matmul_id_iq1_s_f32_dot2_f16acc_data[] = "matmul_id_iq1_s_f32_dot2_f16acc";

const uint64_t matmul_id_iq1_s_f32_f16acc_len = 39352;
const unsigned char matmul_id_iq1_s_f32_f16acc_data[] = "matmul_id_iq1_s_f32_f16acc";

const uint64_t matmul_id_iq1_s_f32_fp32_len = 38400;
const unsigned char matmul_id_iq1_s_f32_fp32_data[] = "matmul_id_iq1_s_f32_fp32";

const uint64_t matmul_id_iq2_s_f16_len = 45708;
const unsigned char matmul_id_iq2_s_f16_data[] = "matmul_id_iq2_s_f16";

const uint64_t matmul_id_iq2_s_f16_dot2_len = 59456;
const unsigned char matmul_id_iq2_s_f16_dot2_data[] = "matmul_id_iq2_s_f16_dot2";

const uint64_t matmul_id_iq2_s_f16_dot2_f16acc_len = 60092;
const unsigned char matmul_id_iq2_s_f16_dot2_f16acc_data[] = "matmul_id_iq2_s_f16_dot2_f16acc";

const uint64_t matmul_id_iq2_s_f16_f16acc_len = 46012;
const unsigned char matmul_id_iq2_s_f16_f16acc_data[] = "matmul_id_iq2_s_f16_f16acc";

const uint64_t matmul_id_iq2_s_f16_fp32_len = 45204;
const unsigned char matmul_id_iq2_s_f16_fp32_data[] = "matmul_id_iq2_s_f16_fp32";

const uint64_t matmul_id_iq2_s_f32_len = 45788;
const unsigned char matmul_id_iq2_s_f32_data[] = "matmul_id_iq2_s_f32";

const uint64_t matmul_id_iq2_s_f32_dot2_len = 59552;
const unsigned char matmul_id_iq2_s_f32_dot2_data[] = "matmul_id_iq2_s_f32_dot2";

const uint64_t matmul_id_iq2_s_f32_dot2_f16acc_len = 60188;
const unsigned char matmul_id_iq2_s_f32_dot2_f16acc_data[] = "matmul_id_iq2_s_f32_dot2_f16acc";

const uint64_t matmul_id_iq2_s_f32_f16acc_len = 46092;
const unsigned char matmul_id_iq2_s_f32_f16acc_data[] = "matmul_id_iq2_s_f32_f16acc";

const uint64_t matmul_id_iq2_s_f32_fp32_len = 45124;
const unsigned char matmul_id_iq2_s_f32_fp32_data[] = "matmul_id_iq2_s_f32_fp32";

const uint64_t matmul_id_iq2_xs_f16_len = 33284;
const unsigned char matmul_id_iq2_xs_f16_data[] = "matmul_id_iq2_xs_f16";

const uint64_t matmul_id_iq2_xs_f16_dot2_len = 46860;
const unsigned char matmul_id_iq2_xs_f16_dot2_data[] = "matmul_id_iq2_xs_f16_dot2";

const uint64_t matmul_id_iq2_xs_f16_dot2_f16acc_len = 47496;
const unsigned char matmul_id_iq2_xs_f16_dot2_f16acc_data[] = "matmul_id_iq2_xs_f16_dot2_f16acc";

const uint64_t matmul_id_iq2_xs_f16_f16acc_len = 33588;
const unsigned char matmul_id_iq2_xs_f16_f16acc_data[] = "matmul_id_iq2_xs_f16_f16acc";

const uint64_t matmul_id_iq2_xs_f16_fp32_len = 32780;
const unsigned char matmul_id_iq2_xs_f16_fp32_data[] = "matmul_id_iq2_xs_f16_fp32";

const uint64_t matmul_id_iq2_xs_f32_len = 33364;
const unsigned char matmul_id_iq2_xs_f32_data[] = "matmul_id_iq2_xs_f32";

const uint64_t matmul_id_iq2_xs_f32_dot2_len = 46956;
const unsigned char matmul_id_iq2_xs_f32_dot2_data[] = "matmul_id_iq2_xs_f32_dot2";

const uint64_t matmul_id_iq2_xs_f32_dot2_f16acc_len = 47592;
const unsigned char matmul_id_iq2_xs_f32_dot2_f16acc_data[] = "matmul_id_iq2_xs_f32_dot2_f16acc";

const uint64_t matmul_id_iq2_xs_f32_f16acc_len = 33668;
const unsigned char matmul_id_iq2_xs_f32_f16acc_data[] = "matmul_id_iq2_xs_f32_f16acc";

const uint64_t matmul_id_iq2_xs_f32_fp32_len = 32700;
const unsigned char matmul_id_iq2_xs_f32_fp32_data[] = "matmul_id_iq2_xs_f32_fp32";

const uint64_t matmul_id_iq2_xxs_f16_len = 27168;
const unsigned char matmul_id_iq2_xxs_f16_data[] = "matmul_id_iq2_xxs_f16";

const uint64_t matmul_id_iq2_xxs_f16_dot2_len = 40824;
const unsigned char matmul_id_iq2_xxs_f16_dot2_data[] = "matmul_id_iq2_xxs_f16_dot2";

const uint64_t matmul_id_iq2_xxs_f16_dot2_f16acc_len = 41460;
const unsigned char matmul_id_iq2_xxs_f16_dot2_f16acc_data[] = "matmul_id_iq2_xxs_f16_dot2_f16acc";

const uint64_t matmul_id_iq2_xxs_f16_f16acc_len = 27472;
const unsigned char matmul_id_iq2_xxs_f16_f16acc_data[] = "matmul_id_iq2_xxs_f16_f16acc";

const uint64_t matmul_id_iq2_xxs_f16_fp32_len = 26664;
const unsigned char matmul_id_iq2_xxs_f16_fp32_data[] = "matmul_id_iq2_xxs_f16_fp32";

const uint64_t matmul_id_iq2_xxs_f32_len = 27248;
const unsigned char matmul_id_iq2_xxs_f32_data[] = "matmul_id_iq2_xxs_f32";

const uint64_t matmul_id_iq2_xxs_f32_dot2_len = 40920;
const unsigned char matmul_id_iq2_xxs_f32_dot2_data[] = "matmul_id_iq2_xxs_f32_dot2";

const uint64_t matmul_id_iq2_xxs_f32_dot2_f16acc_len = 41556;
const unsigned char matmul_id_iq2_xxs_f32_dot2_f16acc_data[] = "matmul_id_iq2_xxs_f32_dot2_f16acc";

const uint64_t matmul_id_iq2_xxs_f32_f16acc_len = 27552;
const unsigned char matmul_id_iq2_xxs_f32_f16acc_data[] = "matmul_id_iq2_xxs_f32_f16acc";

const uint64_t matmul_id_iq2_xxs_f32_fp32_len = 26584;
const unsigned char matmul_id_iq2_xxs_f32_fp32_data[] = "matmul_id_iq2_xxs_f32_fp32";

const uint64_t matmul_id_iq3_s_f16_len = 28964;
const unsigned char matmul_id_iq3_s_f16_data[] = "matmul_id_iq3_s_f16";

const uint64_t matmul_id_iq3_s_f16_dot2_len = 42404;
const unsigned char matmul_id_iq3_s_f16_dot2_data[] = "matmul_id_iq3_s_f16_dot2";

const uint64_t matmul_id_iq3_s_f16_dot2_f16acc_len = 43056;
const unsigned char matmul_id_iq3_s_f16_dot2_f16acc_data[] = "matmul_id_iq3_s_f16_dot2_f16acc";

const uint64_t matmul_id_iq3_s_f16_f16acc_len = 29268;
const unsigned char matmul_id_iq3_s_f16_f16acc_data[] = "matmul_id_iq3_s_f16_f16acc";

const uint64_t matmul_id_iq3_s_f16_fp32_len = 28524;
const unsigned char matmul_id_iq3_s_f16_fp32_data[] = "matmul_id_iq3_s_f16_fp32";

const uint64_t matmul_id_iq3_s_f32_len = 29044;
const unsigned char matmul_id_iq3_s_f32_data[] = "matmul_id_iq3_s_f32";

const uint64_t matmul_id_iq3_s_f32_dot2_len = 42500;
const unsigned char matmul_id_iq3_s_f32_dot2_data[] = "matmul_id_iq3_s_f32_dot2";

const uint64_t matmul_id_iq3_s_f32_dot2_f16acc_len = 43152;
const unsigned char matmul_id_iq3_s_f32_dot2_f16acc_data[] = "matmul_id_iq3_s_f32_dot2_f16acc";

const uint64_t matmul_id_iq3_s_f32_f16acc_len = 29348;
const unsigned char matmul_id_iq3_s_f32_f16acc_data[] = "matmul_id_iq3_s_f32_f16acc";

const uint64_t matmul_id_iq3_s_f32_fp32_len = 28444;
const unsigned char matmul_id_iq3_s_f32_fp32_data[] = "matmul_id_iq3_s_f32_fp32";

const uint64_t matmul_id_iq3_xxs_f16_len = 23908;
const unsigned char matmul_id_iq3_xxs_f16_data[] = "matmul_id_iq3_xxs_f16";

const uint64_t matmul_id_iq3_xxs_f16_dot2_len = 36484;
const unsigned char matmul_id_iq3_xxs_f16_dot2_data[] = "matmul_id_iq3_xxs_f16_dot2";

const uint64_t matmul_id_iq3_xxs_f16_dot2_f16acc_len = 37136;
const unsigned char matmul_id_iq3_xxs_f16_dot2_f16acc_data[] = "matmul_id_iq3_xxs_f16_dot2_f16acc";

const uint64_t matmul_id_iq3_xxs_f16_f16acc_len = 24212;
const unsigned char matmul_id_iq3_xxs_f16_f16acc_data[] = "matmul_id_iq3_xxs_f16_f16acc";

const uint64_t matmul_id_iq3_xxs_f16_fp32_len = 23468;
const unsigned char matmul_id_iq3_xxs_f16_fp32_data[] = "matmul_id_iq3_xxs_f16_fp32";

const uint64_t matmul_id_iq3_xxs_f32_len = 23988;
const unsigned char matmul_id_iq3_xxs_f32_data[] = "matmul_id_iq3_xxs_f32";

const uint64_t matmul_id_iq3_xxs_f32_dot2_len = 36580;
const unsigned char matmul_id_iq3_xxs_f32_dot2_data[] = "matmul_id_iq3_xxs_f32_dot2";

const uint64_t matmul_id_iq3_xxs_f32_dot2_f16acc_len = 37232;
const unsigned char matmul_id_iq3_xxs_f32_dot2_f16acc_data[] = "matmul_id_iq3_xxs_f32_dot2_f16acc";

const uint64_t matmul_id_iq3_xxs_f32_f16acc_len = 24292;
const unsigned char matmul_id_iq3_xxs_f32_f16acc_data[] = "matmul_id_iq3_xxs_f32_f16acc";

const uint64_t matmul_id_iq3_xxs_f32_fp32_len = 23388;
const unsigned char matmul_id_iq3_xxs_f32_fp32_data[] = "matmul_id_iq3_xxs_f32_fp32";

const uint64_t matmul_id_iq4_nl_f16_len = 17252;
const unsigned char matmul_id_iq4_nl_f16_data[] = "matmul_id_iq4_nl_f16";

const uint64_t matmul_id_iq4_nl_f16_dot2_len = 29316;
const unsigned char matmul_id_iq4_nl_f16_dot2_data[] = "matmul_id_iq4_nl_f16_dot2";

const uint64_t matmul_id_iq4_nl_f16_dot2_f16acc_len = 29936;
const unsigned char matmul_id_iq4_nl_f16_dot2_f16acc_data[] = "matmul_id_iq4_nl_f16_dot2_f16acc";

const uint64_t matmul_id_iq4_nl_f16_f16acc_len = 17556;
const unsigned char matmul_id_iq4_nl_f16_f16acc_data[] = "matmul_id_iq4_nl_f16_f16acc";

const uint64_t matmul_id_iq4_nl_f16_fp32_len = 16908;
const unsigned char matmul_id_iq4_nl_f16_fp32_data[] = "matmul_id_iq4_nl_f16_fp32";

const uint64_t matmul_id_iq4_nl_f32_len = 17348;
const unsigned char matmul_id_iq4_nl_f32_data[] = "matmul_id_iq4_nl_f32";

const uint64_t matmul_id_iq4_nl_f32_dot2_len = 29428;
const unsigned char matmul_id_iq4_nl_f32_dot2_data[] = "matmul_id_iq4_nl_f32_dot2";

const uint64_t matmul_id_iq4_nl_f32_dot2_f16acc_len = 30048;
const unsigned char matmul_id_iq4_nl_f32_dot2_f16acc_data[] = "matmul_id_iq4_nl_f32_dot2_f16acc";

const uint64_t matmul_id_iq4_nl_f32_f16acc_len = 17652;
const unsigned char matmul_id_iq4_nl_f32_f16acc_data[] = "matmul_id_iq4_nl_f32_f16acc";

const uint64_t matmul_id_iq4_nl_f32_fp32_len = 16828;
const unsigned char matmul_id_iq4_nl_f32_fp32_data[] = "matmul_id_iq4_nl_f32_fp32";

const uint64_t matmul_id_iq4_xs_f16_len = 19220;
const unsigned char matmul_id_iq4_xs_f16_data[] = "matmul_id_iq4_xs_f16";

const uint64_t matmul_id_iq4_xs_f16_dot2_len = 32556;
const unsigned char matmul_id_iq4_xs_f16_dot2_data[] = "matmul_id_iq4_xs_f16_dot2";

const uint64_t matmul_id_iq4_xs_f16_dot2_f16acc_len = 33224;
const unsigned char matmul_id_iq4_xs_f16_dot2_f16acc_data[] = "matmul_id_iq4_xs_f16_dot2_f16acc";

const uint64_t matmul_id_iq4_xs_f16_f16acc_len = 19540;
const unsigned char matmul_id_iq4_xs_f16_f16acc_data[] = "matmul_id_iq4_xs_f16_f16acc";

const uint64_t matmul_id_iq4_xs_f16_fp32_len = 18652;
const unsigned char matmul_id_iq4_xs_f16_fp32_data[] = "matmul_id_iq4_xs_f16_fp32";

const uint64_t matmul_id_iq4_xs_f32_len = 19300;
const unsigned char matmul_id_iq4_xs_f32_data[] = "matmul_id_iq4_xs_f32";

const uint64_t matmul_id_iq4_xs_f32_dot2_len = 32652;
const unsigned char matmul_id_iq4_xs_f32_dot2_data[] = "matmul_id_iq4_xs_f32_dot2";

const uint64_t matmul_id_iq4_xs_f32_dot2_f16acc_len = 33320;
const unsigned char matmul_id_iq4_xs_f32_dot2_f16acc_data[] = "matmul_id_iq4_xs_f32_dot2_f16acc";

const uint64_t matmul_id_iq4_xs_f32_f16acc_len = 19620;
const unsigned char matmul_id_iq4_xs_f32_f16acc_data[] = "matmul_id_iq4_xs_f32_f16acc";

const uint64_t matmul_id_iq4_xs_f32_fp32_len = 18572;
const unsigned char matmul_id_iq4_xs_f32_fp32_data[] = "matmul_id_iq4_xs_f32_fp32";

const uint64_t matmul_id_mxfp4_f16_len = 17752;
const unsigned char matmul_id_mxfp4_f16_data[] = "matmul_id_mxfp4_f16";

const uint64_t matmul_id_mxfp4_f16_dot2_len = 29800;
const unsigned char matmul_id_mxfp4_f16_dot2_data[] = "matmul_id_mxfp4_f16_dot2";

const uint64_t matmul_id_mxfp4_f16_dot2_f16acc_len = 30452;
const unsigned char matmul_id_mxfp4_f16_dot2_f16acc_data[] = "matmul_id_mxfp4_f16_dot2_f16acc";

const uint64_t matmul_id_mxfp4_f16_f16acc_len = 18056;
const unsigned char matmul_id_mxfp4_f16_f16acc_data[] = "matmul_id_mxfp4_f16_f16acc";

const uint64_t matmul_id_mxfp4_f16_fp32_len = 17328;
const unsigned char matmul_id_mxfp4_f16_fp32_data[] = "matmul_id_mxfp4_f16_fp32";

const uint64_t matmul_id_mxfp4_f32_len = 17824;
const unsigned char matmul_id_mxfp4_f32_data[] = "matmul_id_mxfp4_f32";

const uint64_t matmul_id_mxfp4_f32_dot2_len = 29888;
const unsigned char matmul_id_mxfp4_f32_dot2_data[] = "matmul_id_mxfp4_f32_dot2";

const uint64_t matmul_id_mxfp4_f32_dot2_f16acc_len = 30540;
const unsigned char matmul_id_mxfp4_f32_dot2_f16acc_data[] = "matmul_id_mxfp4_f32_dot2_f16acc";

const uint64_t matmul_id_mxfp4_f32_f16acc_len = 18128;
const unsigned char matmul_id_mxfp4_f32_f16acc_data[] = "matmul_id_mxfp4_f32_f16acc";

const uint64_t matmul_id_mxfp4_f32_fp32_len = 17212;
const unsigned char matmul_id_mxfp4_f32_fp32_data[] = "matmul_id_mxfp4_f32_fp32";

const uint64_t matmul_id_nvfp4_f16_len = 18568;
const unsigned char matmul_id_nvfp4_f16_data[] = "matmul_id_nvfp4_f16";

const uint64_t matmul_id_nvfp4_f16_dot2_len = 31944;
const unsigned char matmul_id_nvfp4_f16_dot2_data[] = "matmul_id_nvfp4_f16_dot2";

const uint64_t matmul_id_nvfp4_f16_dot2_f16acc_len = 32612;
const unsigned char matmul_id_nvfp4_f16_dot2_f16acc_data[] = "matmul_id_nvfp4_f16_dot2_f16acc";

const uint64_t matmul_id_nvfp4_f16_f16acc_len = 18888;
const unsigned char matmul_id_nvfp4_f16_f16acc_data[] = "matmul_id_nvfp4_f16_f16acc";

const uint64_t matmul_id_nvfp4_f16_fp32_len = 18144;
const unsigned char matmul_id_nvfp4_f16_fp32_data[] = "matmul_id_nvfp4_f16_fp32";

const uint64_t matmul_id_nvfp4_f32_len = 18648;
const unsigned char matmul_id_nvfp4_f32_data[] = "matmul_id_nvfp4_f32";

const uint64_t matmul_id_nvfp4_f32_dot2_len = 32040;
const unsigned char matmul_id_nvfp4_f32_dot2_data[] = "matmul_id_nvfp4_f32_dot2";

const uint64_t matmul_id_nvfp4_f32_dot2_f16acc_len = 32708;
const unsigned char matmul_id_nvfp4_f32_dot2_f16acc_data[] = "matmul_id_nvfp4_f32_dot2_f16acc";

const uint64_t matmul_id_nvfp4_f32_f16acc_len = 18968;
const unsigned char matmul_id_nvfp4_f32_f16acc_data[] = "matmul_id_nvfp4_f32_f16acc";

const uint64_t matmul_id_nvfp4_f32_fp32_len = 18036;
const unsigned char matmul_id_nvfp4_f32_fp32_data[] = "matmul_id_nvfp4_f32_fp32";

const uint64_t matmul_id_quant_f16_len = 49248;
const unsigned char matmul_id_quant_f16_data[] = "matmul_id_quant_f16";

const uint64_t matmul_id_quant_f16_dot2_len = 77408;
const unsigned char matmul_id_quant_f16_dot2_data[] = "matmul_id_quant_f16_dot2";

const uint64_t matmul_id_quant_f16_dot2_f16acc_len = 78076;
const unsigned char matmul_id_quant_f16_dot2_f16acc_data[] = "matmul_id_quant_f16_dot2_f16acc";

const uint64_t matmul_id_quant_f16_f16acc_len = 49600;
const unsigned char matmul_id_quant_f16_f16acc_data[] = "matmul_id_quant_f16_f16acc";

const uint64_t matmul_id_quant_f16_fp32_len = 48184;
const unsigned char matmul_id_quant_f16_fp32_data[] = "matmul_id_quant_f16_fp32";

const uint64_t matmul_id_quant_f32_len = 49328;
const unsigned char matmul_id_quant_f32_data[] = "matmul_id_quant_f32";

const uint64_t matmul_id_quant_f32_dot2_len = 77504;
const unsigned char matmul_id_quant_f32_dot2_data[] = "matmul_id_quant_f32_dot2";

const uint64_t matmul_id_quant_f32_dot2_f16acc_len = 78172;
const unsigned char matmul_id_quant_f32_dot2_f16acc_data[] = "matmul_id_quant_f32_dot2_f16acc";

const uint64_t matmul_id_quant_f32_f16acc_len = 49680;
const unsigned char matmul_id_quant_f32_f16acc_data[] = "matmul_id_quant_f32_f16acc";

const uint64_t matmul_id_quant_f32_fp32_len = 48104;
const unsigned char matmul_id_quant_f32_fp32_data[] = "matmul_id_quant_f32_fp32";

const uint64_t matmul_id_subgroup_bf16_len = 34624;
const unsigned char matmul_id_subgroup_bf16_data[] = "matmul_id_subgroup_bf16";

const uint64_t matmul_id_subgroup_bf16_cm1_len = 31248;
const unsigned char matmul_id_subgroup_bf16_cm1_data[] = "matmul_id_subgroup_bf16_cm1";

const uint64_t matmul_id_subgroup_bf16_f16acc_len = 35464;
const unsigned char matmul_id_subgroup_bf16_f16acc_data[] = "matmul_id_subgroup_bf16_f16acc";

const uint64_t matmul_id_subgroup_bf16_f16acc_cm1_len = 32024;
const unsigned char matmul_id_subgroup_bf16_f16acc_cm1_data[] = "matmul_id_subgroup_bf16_f16acc_cm1";

const uint64_t matmul_id_subgroup_bf16_fp32_len = 34572;
const unsigned char matmul_id_subgroup_bf16_fp32_data[] = "matmul_id_subgroup_bf16_fp32";

const uint64_t matmul_id_subgroup_f16_len = 33268;
const unsigned char matmul_id_subgroup_f16_data[] = "matmul_id_subgroup_f16";

const uint64_t matmul_id_subgroup_f16_cm1_len = 31900;
const unsigned char matmul_id_subgroup_f16_cm1_data[] = "matmul_id_subgroup_f16_cm1";

const uint64_t matmul_id_subgroup_f16_dot2_len = 35324;
const unsigned char matmul_id_subgroup_f16_dot2_data[] = "matmul_id_subgroup_f16_dot2";

const uint64_t matmul_id_subgroup_f16_dot2_f16acc_len = 35944;
const unsigned char matmul_id_subgroup_f16_dot2_f16acc_data[] = "matmul_id_subgroup_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_f16_f16acc_len = 33476;
const unsigned char matmul_id_subgroup_f16_f16acc_data[] = "matmul_id_subgroup_f16_f16acc";

const uint64_t matmul_id_subgroup_f16_f16acc_cm1_len = 32648;
const unsigned char matmul_id_subgroup_f16_f16acc_cm1_data[] = "matmul_id_subgroup_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_f16_f32_len = 33396;
const unsigned char matmul_id_subgroup_f16_f32_data[] = "matmul_id_subgroup_f16_f32";

const uint64_t matmul_id_subgroup_f16_f32_cm1_len = 32028;
const unsigned char matmul_id_subgroup_f16_f32_cm1_data[] = "matmul_id_subgroup_f16_f32_cm1";

const uint64_t matmul_id_subgroup_f16_f32_dot2_len = 35452;
const unsigned char matmul_id_subgroup_f16_f32_dot2_data[] = "matmul_id_subgroup_f16_f32_dot2";

const uint64_t matmul_id_subgroup_f16_f32_dot2_f16acc_len = 36072;
const unsigned char matmul_id_subgroup_f16_f32_dot2_f16acc_data[] = "matmul_id_subgroup_f16_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_f16_f32_f16acc_len = 33604;
const unsigned char matmul_id_subgroup_f16_f32_f16acc_data[] = "matmul_id_subgroup_f16_f32_f16acc";

const uint64_t matmul_id_subgroup_f16_f32_f16acc_cm1_len = 32776;
const unsigned char matmul_id_subgroup_f16_f32_f16acc_cm1_data[] = "matmul_id_subgroup_f16_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_f16_f32_fp32_len = 32568;
const unsigned char matmul_id_subgroup_f16_f32_fp32_data[] = "matmul_id_subgroup_f16_f32_fp32";

const uint64_t matmul_id_subgroup_f16_fp32_len = 32616;
const unsigned char matmul_id_subgroup_f16_fp32_data[] = "matmul_id_subgroup_f16_fp32";

const uint64_t matmul_id_subgroup_f32_f16_len = 33396;
const unsigned char matmul_id_subgroup_f32_f16_data[] = "matmul_id_subgroup_f32_f16";

const uint64_t matmul_id_subgroup_f32_f16_cm1_len = 31800;
const unsigned char matmul_id_subgroup_f32_f16_cm1_data[] = "matmul_id_subgroup_f32_f16_cm1";

const uint64_t matmul_id_subgroup_f32_f16_dot2_len = 35224;
const unsigned char matmul_id_subgroup_f32_f16_dot2_data[] = "matmul_id_subgroup_f32_f16_dot2";

const uint64_t matmul_id_subgroup_f32_f16_dot2_f16acc_len = 35844;
const unsigned char matmul_id_subgroup_f32_f16_dot2_f16acc_data[] = "matmul_id_subgroup_f32_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_f32_f16_f16acc_len = 33604;
const unsigned char matmul_id_subgroup_f32_f16_f16acc_data[] = "matmul_id_subgroup_f32_f16_f16acc";

const uint64_t matmul_id_subgroup_f32_f16_f16acc_cm1_len = 32548;
const unsigned char matmul_id_subgroup_f32_f16_f16acc_cm1_data[] = "matmul_id_subgroup_f32_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_f32_f16_fp32_len = 32568;
const unsigned char matmul_id_subgroup_f32_f16_fp32_data[] = "matmul_id_subgroup_f32_f16_fp32";

const uint64_t matmul_id_subgroup_f32_f32_len = 33420;
const unsigned char matmul_id_subgroup_f32_f32_data[] = "matmul_id_subgroup_f32_f32";

const uint64_t matmul_id_subgroup_f32_f32_cm1_len = 31840;
const unsigned char matmul_id_subgroup_f32_f32_cm1_data[] = "matmul_id_subgroup_f32_f32_cm1";

const uint64_t matmul_id_subgroup_f32_f32_dot2_len = 35264;
const unsigned char matmul_id_subgroup_f32_f32_dot2_data[] = "matmul_id_subgroup_f32_f32_dot2";

const uint64_t matmul_id_subgroup_f32_f32_dot2_f16acc_len = 35884;
const unsigned char matmul_id_subgroup_f32_f32_dot2_f16acc_data[] = "matmul_id_subgroup_f32_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_f32_f32_f16acc_len = 33628;
const unsigned char matmul_id_subgroup_f32_f32_f16acc_data[] = "matmul_id_subgroup_f32_f32_f16acc";

const uint64_t matmul_id_subgroup_f32_f32_f16acc_cm1_len = 32588;
const unsigned char matmul_id_subgroup_f32_f32_f16acc_cm1_data[] = "matmul_id_subgroup_f32_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_f32_f32_fp32_len = 32436;
const unsigned char matmul_id_subgroup_f32_f32_fp32_data[] = "matmul_id_subgroup_f32_f32_fp32";

const uint64_t matmul_id_subgroup_iq1_m_f16_len = 54888;
const unsigned char matmul_id_subgroup_iq1_m_f16_data[] = "matmul_id_subgroup_iq1_m_f16";

const uint64_t matmul_id_subgroup_iq1_m_f16_cm1_len = 55000;
const unsigned char matmul_id_subgroup_iq1_m_f16_cm1_data[] = "matmul_id_subgroup_iq1_m_f16_cm1";

const uint64_t matmul_id_subgroup_iq1_m_f16_dot2_len = 57180;
const unsigned char matmul_id_subgroup_iq1_m_f16_dot2_data[] = "matmul_id_subgroup_iq1_m_f16_dot2";

const uint64_t matmul_id_subgroup_iq1_m_f16_dot2_f16acc_len = 57848;
const unsigned char matmul_id_subgroup_iq1_m_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq1_m_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq1_m_f16_f16acc_len = 55208;
const unsigned char matmul_id_subgroup_iq1_m_f16_f16acc_data[] = "matmul_id_subgroup_iq1_m_f16_f16acc";

const uint64_t matmul_id_subgroup_iq1_m_f16_f16acc_cm1_len = 55748;
const unsigned char matmul_id_subgroup_iq1_m_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq1_m_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq1_m_f16_fp32_len = 54416;
const unsigned char matmul_id_subgroup_iq1_m_f16_fp32_data[] = "matmul_id_subgroup_iq1_m_f16_fp32";

const uint64_t matmul_id_subgroup_iq1_m_f32_len = 54968;
const unsigned char matmul_id_subgroup_iq1_m_f32_data[] = "matmul_id_subgroup_iq1_m_f32";

const uint64_t matmul_id_subgroup_iq1_m_f32_cm1_len = 55096;
const unsigned char matmul_id_subgroup_iq1_m_f32_cm1_data[] = "matmul_id_subgroup_iq1_m_f32_cm1";

const uint64_t matmul_id_subgroup_iq1_m_f32_dot2_len = 57276;
const unsigned char matmul_id_subgroup_iq1_m_f32_dot2_data[] = "matmul_id_subgroup_iq1_m_f32_dot2";

const uint64_t matmul_id_subgroup_iq1_m_f32_dot2_f16acc_len = 57944;
const unsigned char matmul_id_subgroup_iq1_m_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq1_m_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq1_m_f32_f16acc_len = 55288;
const unsigned char matmul_id_subgroup_iq1_m_f32_f16acc_data[] = "matmul_id_subgroup_iq1_m_f32_f16acc";

const uint64_t matmul_id_subgroup_iq1_m_f32_f16acc_cm1_len = 55844;
const unsigned char matmul_id_subgroup_iq1_m_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq1_m_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq1_m_f32_fp32_len = 54308;
const unsigned char matmul_id_subgroup_iq1_m_f32_fp32_data[] = "matmul_id_subgroup_iq1_m_f32_fp32";

const uint64_t matmul_id_subgroup_iq1_s_f16_len = 54240;
const unsigned char matmul_id_subgroup_iq1_s_f16_data[] = "matmul_id_subgroup_iq1_s_f16";

const uint64_t matmul_id_subgroup_iq1_s_f16_cm1_len = 53528;
const unsigned char matmul_id_subgroup_iq1_s_f16_cm1_data[] = "matmul_id_subgroup_iq1_s_f16_cm1";

const uint64_t matmul_id_subgroup_iq1_s_f16_dot2_len = 55724;
const unsigned char matmul_id_subgroup_iq1_s_f16_dot2_data[] = "matmul_id_subgroup_iq1_s_f16_dot2";

const uint64_t matmul_id_subgroup_iq1_s_f16_dot2_f16acc_len = 56376;
const unsigned char matmul_id_subgroup_iq1_s_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq1_s_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq1_s_f16_f16acc_len = 54544;
const unsigned char matmul_id_subgroup_iq1_s_f16_f16acc_data[] = "matmul_id_subgroup_iq1_s_f16_f16acc";

const uint64_t matmul_id_subgroup_iq1_s_f16_f16acc_cm1_len = 54276;
const unsigned char matmul_id_subgroup_iq1_s_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq1_s_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq1_s_f16_fp32_len = 53768;
const unsigned char matmul_id_subgroup_iq1_s_f16_fp32_data[] = "matmul_id_subgroup_iq1_s_f16_fp32";

const uint64_t matmul_id_subgroup_iq1_s_f32_len = 54336;
const unsigned char matmul_id_subgroup_iq1_s_f32_data[] = "matmul_id_subgroup_iq1_s_f32";

const uint64_t matmul_id_subgroup_iq1_s_f32_cm1_len = 53640;
const unsigned char matmul_id_subgroup_iq1_s_f32_cm1_data[] = "matmul_id_subgroup_iq1_s_f32_cm1";

const uint64_t matmul_id_subgroup_iq1_s_f32_dot2_len = 55836;
const unsigned char matmul_id_subgroup_iq1_s_f32_dot2_data[] = "matmul_id_subgroup_iq1_s_f32_dot2";

const uint64_t matmul_id_subgroup_iq1_s_f32_dot2_f16acc_len = 56488;
const unsigned char matmul_id_subgroup_iq1_s_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq1_s_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq1_s_f32_f16acc_len = 54640;
const unsigned char matmul_id_subgroup_iq1_s_f32_f16acc_data[] = "matmul_id_subgroup_iq1_s_f32_f16acc";

const uint64_t matmul_id_subgroup_iq1_s_f32_f16acc_cm1_len = 54388;
const unsigned char matmul_id_subgroup_iq1_s_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq1_s_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq1_s_f32_fp32_len = 53688;
const unsigned char matmul_id_subgroup_iq1_s_f32_fp32_data[] = "matmul_id_subgroup_iq1_s_f32_fp32";

const uint64_t matmul_id_subgroup_iq2_s_f16_len = 60996;
const unsigned char matmul_id_subgroup_iq2_s_f16_data[] = "matmul_id_subgroup_iq2_s_f16";

const uint64_t matmul_id_subgroup_iq2_s_f16_cm1_len = 61904;
const unsigned char matmul_id_subgroup_iq2_s_f16_cm1_data[] = "matmul_id_subgroup_iq2_s_f16_cm1";

const uint64_t matmul_id_subgroup_iq2_s_f16_dot2_len = 64108;
const unsigned char matmul_id_subgroup_iq2_s_f16_dot2_data[] = "matmul_id_subgroup_iq2_s_f16_dot2";

const uint64_t matmul_id_subgroup_iq2_s_f16_dot2_f16acc_len = 64744;
const unsigned char matmul_id_subgroup_iq2_s_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_s_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_s_f16_f16acc_len = 61300;
const unsigned char matmul_id_subgroup_iq2_s_f16_f16acc_data[] = "matmul_id_subgroup_iq2_s_f16_f16acc";

const uint64_t matmul_id_subgroup_iq2_s_f16_f16acc_cm1_len = 62636;
const unsigned char matmul_id_subgroup_iq2_s_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_s_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_s_f16_fp32_len = 60492;
const unsigned char matmul_id_subgroup_iq2_s_f16_fp32_data[] = "matmul_id_subgroup_iq2_s_f16_fp32";

const uint64_t matmul_id_subgroup_iq2_s_f32_len = 61076;
const unsigned char matmul_id_subgroup_iq2_s_f32_data[] = "matmul_id_subgroup_iq2_s_f32";

const uint64_t matmul_id_subgroup_iq2_s_f32_cm1_len = 62000;
const unsigned char matmul_id_subgroup_iq2_s_f32_cm1_data[] = "matmul_id_subgroup_iq2_s_f32_cm1";

const uint64_t matmul_id_subgroup_iq2_s_f32_dot2_len = 64204;
const unsigned char matmul_id_subgroup_iq2_s_f32_dot2_data[] = "matmul_id_subgroup_iq2_s_f32_dot2";

const uint64_t matmul_id_subgroup_iq2_s_f32_dot2_f16acc_len = 64840;
const unsigned char matmul_id_subgroup_iq2_s_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_s_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_s_f32_f16acc_len = 61380;
const unsigned char matmul_id_subgroup_iq2_s_f32_f16acc_data[] = "matmul_id_subgroup_iq2_s_f32_f16acc";

const uint64_t matmul_id_subgroup_iq2_s_f32_f16acc_cm1_len = 62732;
const unsigned char matmul_id_subgroup_iq2_s_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_s_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_s_f32_fp32_len = 60412;
const unsigned char matmul_id_subgroup_iq2_s_f32_fp32_data[] = "matmul_id_subgroup_iq2_s_f32_fp32";

const uint64_t matmul_id_subgroup_iq2_xs_f16_len = 48572;
const unsigned char matmul_id_subgroup_iq2_xs_f16_data[] = "matmul_id_subgroup_iq2_xs_f16";

const uint64_t matmul_id_subgroup_iq2_xs_f16_cm1_len = 49308;
const unsigned char matmul_id_subgroup_iq2_xs_f16_cm1_data[] = "matmul_id_subgroup_iq2_xs_f16_cm1";

const uint64_t matmul_id_subgroup_iq2_xs_f16_dot2_len = 51512;
const unsigned char matmul_id_subgroup_iq2_xs_f16_dot2_data[] = "matmul_id_subgroup_iq2_xs_f16_dot2";

const uint64_t matmul_id_subgroup_iq2_xs_f16_dot2_f16acc_len = 52148;
const unsigned char matmul_id_subgroup_iq2_xs_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_xs_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_xs_f16_f16acc_len = 48876;
const unsigned char matmul_id_subgroup_iq2_xs_f16_f16acc_data[] = "matmul_id_subgroup_iq2_xs_f16_f16acc";

const uint64_t matmul_id_subgroup_iq2_xs_f16_f16acc_cm1_len = 50040;
const unsigned char matmul_id_subgroup_iq2_xs_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_xs_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_xs_f16_fp32_len = 48068;
const unsigned char matmul_id_subgroup_iq2_xs_f16_fp32_data[] = "matmul_id_subgroup_iq2_xs_f16_fp32";

const uint64_t matmul_id_subgroup_iq2_xs_f32_len = 48652;
const unsigned char matmul_id_subgroup_iq2_xs_f32_data[] = "matmul_id_subgroup_iq2_xs_f32";

const uint64_t matmul_id_subgroup_iq2_xs_f32_cm1_len = 49404;
const unsigned char matmul_id_subgroup_iq2_xs_f32_cm1_data[] = "matmul_id_subgroup_iq2_xs_f32_cm1";

const uint64_t matmul_id_subgroup_iq2_xs_f32_dot2_len = 51608;
const unsigned char matmul_id_subgroup_iq2_xs_f32_dot2_data[] = "matmul_id_subgroup_iq2_xs_f32_dot2";

const uint64_t matmul_id_subgroup_iq2_xs_f32_dot2_f16acc_len = 52244;
const unsigned char matmul_id_subgroup_iq2_xs_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_xs_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_xs_f32_f16acc_len = 48956;
const unsigned char matmul_id_subgroup_iq2_xs_f32_f16acc_data[] = "matmul_id_subgroup_iq2_xs_f32_f16acc";

const uint64_t matmul_id_subgroup_iq2_xs_f32_f16acc_cm1_len = 50136;
const unsigned char matmul_id_subgroup_iq2_xs_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_xs_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_xs_f32_fp32_len = 47988;
const unsigned char matmul_id_subgroup_iq2_xs_f32_fp32_data[] = "matmul_id_subgroup_iq2_xs_f32_fp32";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_len = 42408;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_data[] = "matmul_id_subgroup_iq2_xxs_f16";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_cm1_len = 43272;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_cm1_data[] = "matmul_id_subgroup_iq2_xxs_f16_cm1";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_dot2_len = 45476;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_dot2_data[] = "matmul_id_subgroup_iq2_xxs_f16_dot2";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_dot2_f16acc_len = 46112;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_xxs_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_f16acc_len = 42712;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_f16acc_data[] = "matmul_id_subgroup_iq2_xxs_f16_f16acc";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_f16acc_cm1_len = 44004;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_xxs_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_fp32_len = 41904;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_fp32_data[] = "matmul_id_subgroup_iq2_xxs_f16_fp32";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_len = 42488;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_data[] = "matmul_id_subgroup_iq2_xxs_f32";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_cm1_len = 43368;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_cm1_data[] = "matmul_id_subgroup_iq2_xxs_f32_cm1";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_dot2_len = 45572;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_dot2_data[] = "matmul_id_subgroup_iq2_xxs_f32_dot2";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_dot2_f16acc_len = 46208;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq2_xxs_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_f16acc_len = 42792;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_f16acc_data[] = "matmul_id_subgroup_iq2_xxs_f32_f16acc";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_f16acc_cm1_len = 44100;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq2_xxs_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq2_xxs_f32_fp32_len = 41824;
const unsigned char matmul_id_subgroup_iq2_xxs_f32_fp32_data[] = "matmul_id_subgroup_iq2_xxs_f32_fp32";

const uint64_t matmul_id_subgroup_iq3_s_f16_len = 44220;
const unsigned char matmul_id_subgroup_iq3_s_f16_data[] = "matmul_id_subgroup_iq3_s_f16";

const uint64_t matmul_id_subgroup_iq3_s_f16_cm1_len = 44836;
const unsigned char matmul_id_subgroup_iq3_s_f16_cm1_data[] = "matmul_id_subgroup_iq3_s_f16_cm1";

const uint64_t matmul_id_subgroup_iq3_s_f16_dot2_len = 47040;
const unsigned char matmul_id_subgroup_iq3_s_f16_dot2_data[] = "matmul_id_subgroup_iq3_s_f16_dot2";

const uint64_t matmul_id_subgroup_iq3_s_f16_dot2_f16acc_len = 47692;
const unsigned char matmul_id_subgroup_iq3_s_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq3_s_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq3_s_f16_f16acc_len = 44524;
const unsigned char matmul_id_subgroup_iq3_s_f16_f16acc_data[] = "matmul_id_subgroup_iq3_s_f16_f16acc";

const uint64_t matmul_id_subgroup_iq3_s_f16_f16acc_cm1_len = 45584;
const unsigned char matmul_id_subgroup_iq3_s_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq3_s_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq3_s_f16_fp32_len = 43796;
const unsigned char matmul_id_subgroup_iq3_s_f16_fp32_data[] = "matmul_id_subgroup_iq3_s_f16_fp32";

const uint64_t matmul_id_subgroup_iq3_s_f32_len = 44300;
const unsigned char matmul_id_subgroup_iq3_s_f32_data[] = "matmul_id_subgroup_iq3_s_f32";

const uint64_t matmul_id_subgroup_iq3_s_f32_cm1_len = 44932;
const unsigned char matmul_id_subgroup_iq3_s_f32_cm1_data[] = "matmul_id_subgroup_iq3_s_f32_cm1";

const uint64_t matmul_id_subgroup_iq3_s_f32_dot2_len = 47136;
const unsigned char matmul_id_subgroup_iq3_s_f32_dot2_data[] = "matmul_id_subgroup_iq3_s_f32_dot2";

const uint64_t matmul_id_subgroup_iq3_s_f32_dot2_f16acc_len = 47788;
const unsigned char matmul_id_subgroup_iq3_s_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq3_s_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq3_s_f32_f16acc_len = 44604;
const unsigned char matmul_id_subgroup_iq3_s_f32_f16acc_data[] = "matmul_id_subgroup_iq3_s_f32_f16acc";

const uint64_t matmul_id_subgroup_iq3_s_f32_f16acc_cm1_len = 45680;
const unsigned char matmul_id_subgroup_iq3_s_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq3_s_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq3_s_f32_fp32_len = 43716;
const unsigned char matmul_id_subgroup_iq3_s_f32_fp32_data[] = "matmul_id_subgroup_iq3_s_f32_fp32";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_len = 39196;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_data[] = "matmul_id_subgroup_iq3_xxs_f16";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_cm1_len = 38948;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_cm1_data[] = "matmul_id_subgroup_iq3_xxs_f16_cm1";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_dot2_len = 41152;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_dot2_data[] = "matmul_id_subgroup_iq3_xxs_f16_dot2";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_dot2_f16acc_len = 41804;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq3_xxs_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_f16acc_len = 39500;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_f16acc_data[] = "matmul_id_subgroup_iq3_xxs_f16_f16acc";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_f16acc_cm1_len = 39696;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq3_xxs_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_fp32_len = 38772;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_fp32_data[] = "matmul_id_subgroup_iq3_xxs_f16_fp32";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_len = 39276;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_data[] = "matmul_id_subgroup_iq3_xxs_f32";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_cm1_len = 39044;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_cm1_data[] = "matmul_id_subgroup_iq3_xxs_f32_cm1";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_dot2_len = 41248;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_dot2_data[] = "matmul_id_subgroup_iq3_xxs_f32_dot2";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_dot2_f16acc_len = 41900;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq3_xxs_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_f16acc_len = 39580;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_f16acc_data[] = "matmul_id_subgroup_iq3_xxs_f32_f16acc";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_f16acc_cm1_len = 39792;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq3_xxs_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq3_xxs_f32_fp32_len = 38692;
const unsigned char matmul_id_subgroup_iq3_xxs_f32_fp32_data[] = "matmul_id_subgroup_iq3_xxs_f32_fp32";

const uint64_t matmul_id_subgroup_iq4_nl_f16_len = 32444;
const unsigned char matmul_id_subgroup_iq4_nl_f16_data[] = "matmul_id_subgroup_iq4_nl_f16";

const uint64_t matmul_id_subgroup_iq4_nl_f16_cm1_len = 31756;
const unsigned char matmul_id_subgroup_iq4_nl_f16_cm1_data[] = "matmul_id_subgroup_iq4_nl_f16_cm1";

const uint64_t matmul_id_subgroup_iq4_nl_f16_dot2_len = 33952;
const unsigned char matmul_id_subgroup_iq4_nl_f16_dot2_data[] = "matmul_id_subgroup_iq4_nl_f16_dot2";

const uint64_t matmul_id_subgroup_iq4_nl_f16_dot2_f16acc_len = 34572;
const unsigned char matmul_id_subgroup_iq4_nl_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq4_nl_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq4_nl_f16_f16acc_len = 32748;
const unsigned char matmul_id_subgroup_iq4_nl_f16_f16acc_data[] = "matmul_id_subgroup_iq4_nl_f16_f16acc";

const uint64_t matmul_id_subgroup_iq4_nl_f16_f16acc_cm1_len = 32472;
const unsigned char matmul_id_subgroup_iq4_nl_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq4_nl_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq4_nl_f16_fp32_len = 32116;
const unsigned char matmul_id_subgroup_iq4_nl_f16_fp32_data[] = "matmul_id_subgroup_iq4_nl_f16_fp32";

const uint64_t matmul_id_subgroup_iq4_nl_f32_len = 32540;
const unsigned char matmul_id_subgroup_iq4_nl_f32_data[] = "matmul_id_subgroup_iq4_nl_f32";

const uint64_t matmul_id_subgroup_iq4_nl_f32_cm1_len = 31868;
const unsigned char matmul_id_subgroup_iq4_nl_f32_cm1_data[] = "matmul_id_subgroup_iq4_nl_f32_cm1";

const uint64_t matmul_id_subgroup_iq4_nl_f32_dot2_len = 34064;
const unsigned char matmul_id_subgroup_iq4_nl_f32_dot2_data[] = "matmul_id_subgroup_iq4_nl_f32_dot2";

const uint64_t matmul_id_subgroup_iq4_nl_f32_dot2_f16acc_len = 34684;
const unsigned char matmul_id_subgroup_iq4_nl_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq4_nl_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq4_nl_f32_f16acc_len = 32844;
const unsigned char matmul_id_subgroup_iq4_nl_f32_f16acc_data[] = "matmul_id_subgroup_iq4_nl_f32_f16acc";

const uint64_t matmul_id_subgroup_iq4_nl_f32_f16acc_cm1_len = 32584;
const unsigned char matmul_id_subgroup_iq4_nl_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq4_nl_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq4_nl_f32_fp32_len = 32036;
const unsigned char matmul_id_subgroup_iq4_nl_f32_fp32_data[] = "matmul_id_subgroup_iq4_nl_f32_fp32";

const uint64_t matmul_id_subgroup_iq4_xs_f16_len = 34428;
const unsigned char matmul_id_subgroup_iq4_xs_f16_data[] = "matmul_id_subgroup_iq4_xs_f16";

const uint64_t matmul_id_subgroup_iq4_xs_f16_cm1_len = 35076;
const unsigned char matmul_id_subgroup_iq4_xs_f16_cm1_data[] = "matmul_id_subgroup_iq4_xs_f16_cm1";

const uint64_t matmul_id_subgroup_iq4_xs_f16_dot2_len = 37208;
const unsigned char matmul_id_subgroup_iq4_xs_f16_dot2_data[] = "matmul_id_subgroup_iq4_xs_f16_dot2";

const uint64_t matmul_id_subgroup_iq4_xs_f16_dot2_f16acc_len = 37876;
const unsigned char matmul_id_subgroup_iq4_xs_f16_dot2_f16acc_data[] = "matmul_id_subgroup_iq4_xs_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq4_xs_f16_f16acc_len = 34748;
const unsigned char matmul_id_subgroup_iq4_xs_f16_f16acc_data[] = "matmul_id_subgroup_iq4_xs_f16_f16acc";

const uint64_t matmul_id_subgroup_iq4_xs_f16_f16acc_cm1_len = 35808;
const unsigned char matmul_id_subgroup_iq4_xs_f16_f16acc_cm1_data[] = "matmul_id_subgroup_iq4_xs_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq4_xs_f16_fp32_len = 33876;
const unsigned char matmul_id_subgroup_iq4_xs_f16_fp32_data[] = "matmul_id_subgroup_iq4_xs_f16_fp32";

const uint64_t matmul_id_subgroup_iq4_xs_f32_len = 34508;
const unsigned char matmul_id_subgroup_iq4_xs_f32_data[] = "matmul_id_subgroup_iq4_xs_f32";

const uint64_t matmul_id_subgroup_iq4_xs_f32_cm1_len = 35172;
const unsigned char matmul_id_subgroup_iq4_xs_f32_cm1_data[] = "matmul_id_subgroup_iq4_xs_f32_cm1";

const uint64_t matmul_id_subgroup_iq4_xs_f32_dot2_len = 37304;
const unsigned char matmul_id_subgroup_iq4_xs_f32_dot2_data[] = "matmul_id_subgroup_iq4_xs_f32_dot2";

const uint64_t matmul_id_subgroup_iq4_xs_f32_dot2_f16acc_len = 37972;
const unsigned char matmul_id_subgroup_iq4_xs_f32_dot2_f16acc_data[] = "matmul_id_subgroup_iq4_xs_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_iq4_xs_f32_f16acc_len = 34828;
const unsigned char matmul_id_subgroup_iq4_xs_f32_f16acc_data[] = "matmul_id_subgroup_iq4_xs_f32_f16acc";

const uint64_t matmul_id_subgroup_iq4_xs_f32_f16acc_cm1_len = 35904;
const unsigned char matmul_id_subgroup_iq4_xs_f32_f16acc_cm1_data[] = "matmul_id_subgroup_iq4_xs_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_iq4_xs_f32_fp32_len = 33796;
const unsigned char matmul_id_subgroup_iq4_xs_f32_fp32_data[] = "matmul_id_subgroup_iq4_xs_f32_fp32";

const uint64_t matmul_id_subgroup_mxfp4_f16_len = 32944;
const unsigned char matmul_id_subgroup_mxfp4_f16_data[] = "matmul_id_subgroup_mxfp4_f16";

const uint64_t matmul_id_subgroup_mxfp4_f16_cm1_len = 32256;
const unsigned char matmul_id_subgroup_mxfp4_f16_cm1_data[] = "matmul_id_subgroup_mxfp4_f16_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f16_dot2_len = 34436;
const unsigned char matmul_id_subgroup_mxfp4_f16_dot2_data[] = "matmul_id_subgroup_mxfp4_f16_dot2";

const uint64_t matmul_id_subgroup_mxfp4_f16_dot2_f16acc_len = 35088;
const unsigned char matmul_id_subgroup_mxfp4_f16_dot2_f16acc_data[] = "matmul_id_subgroup_mxfp4_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_mxfp4_f16_f16acc_len = 33248;
const unsigned char matmul_id_subgroup_mxfp4_f16_f16acc_data[] = "matmul_id_subgroup_mxfp4_f16_f16acc";

const uint64_t matmul_id_subgroup_mxfp4_f16_f16acc_cm1_len = 33004;
const unsigned char matmul_id_subgroup_mxfp4_f16_f16acc_cm1_data[] = "matmul_id_subgroup_mxfp4_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f16_fp32_len = 32536;
const unsigned char matmul_id_subgroup_mxfp4_f16_fp32_data[] = "matmul_id_subgroup_mxfp4_f16_fp32";

const uint64_t matmul_id_subgroup_mxfp4_f16_ocp_cm1_len = 30988;
const unsigned char matmul_id_subgroup_mxfp4_f16_ocp_cm1_data[] = "matmul_id_subgroup_mxfp4_f16_ocp_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm1_len = 31736;
const unsigned char matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm1_data[] = "matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f32_len = 33016;
const unsigned char matmul_id_subgroup_mxfp4_f32_data[] = "matmul_id_subgroup_mxfp4_f32";

const uint64_t matmul_id_subgroup_mxfp4_f32_cm1_len = 32344;
const unsigned char matmul_id_subgroup_mxfp4_f32_cm1_data[] = "matmul_id_subgroup_mxfp4_f32_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f32_dot2_len = 34524;
const unsigned char matmul_id_subgroup_mxfp4_f32_dot2_data[] = "matmul_id_subgroup_mxfp4_f32_dot2";

const uint64_t matmul_id_subgroup_mxfp4_f32_dot2_f16acc_len = 35176;
const unsigned char matmul_id_subgroup_mxfp4_f32_dot2_f16acc_data[] = "matmul_id_subgroup_mxfp4_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_mxfp4_f32_f16acc_len = 33320;
const unsigned char matmul_id_subgroup_mxfp4_f32_f16acc_data[] = "matmul_id_subgroup_mxfp4_f32_f16acc";

const uint64_t matmul_id_subgroup_mxfp4_f32_f16acc_cm1_len = 33092;
const unsigned char matmul_id_subgroup_mxfp4_f32_f16acc_cm1_data[] = "matmul_id_subgroup_mxfp4_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f32_fp32_len = 32420;
const unsigned char matmul_id_subgroup_mxfp4_f32_fp32_data[] = "matmul_id_subgroup_mxfp4_f32_fp32";

const uint64_t matmul_id_subgroup_mxfp4_f32_ocp_cm1_len = 31076;
const unsigned char matmul_id_subgroup_mxfp4_f32_ocp_cm1_data[] = "matmul_id_subgroup_mxfp4_f32_ocp_cm1";

const uint64_t matmul_id_subgroup_mxfp4_f32_ocp_f16acc_cm1_len = 31824;
const unsigned char matmul_id_subgroup_mxfp4_f32_ocp_f16acc_cm1_data[] = "matmul_id_subgroup_mxfp4_f32_ocp_f16acc_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f16_len = 33744;
const unsigned char matmul_id_subgroup_nvfp4_f16_data[] = "matmul_id_subgroup_nvfp4_f16";

const uint64_t matmul_id_subgroup_nvfp4_f16_cm1_len = 34400;
const unsigned char matmul_id_subgroup_nvfp4_f16_cm1_data[] = "matmul_id_subgroup_nvfp4_f16_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f16_dot2_len = 36580;
const unsigned char matmul_id_subgroup_nvfp4_f16_dot2_data[] = "matmul_id_subgroup_nvfp4_f16_dot2";

const uint64_t matmul_id_subgroup_nvfp4_f16_dot2_f16acc_len = 37248;
const unsigned char matmul_id_subgroup_nvfp4_f16_dot2_f16acc_data[] = "matmul_id_subgroup_nvfp4_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_nvfp4_f16_f16acc_len = 34064;
const unsigned char matmul_id_subgroup_nvfp4_f16_f16acc_data[] = "matmul_id_subgroup_nvfp4_f16_f16acc";

const uint64_t matmul_id_subgroup_nvfp4_f16_f16acc_cm1_len = 35180;
const unsigned char matmul_id_subgroup_nvfp4_f16_f16acc_cm1_data[] = "matmul_id_subgroup_nvfp4_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f16_fp32_len = 33336;
const unsigned char matmul_id_subgroup_nvfp4_f16_fp32_data[] = "matmul_id_subgroup_nvfp4_f16_fp32";

const uint64_t matmul_id_subgroup_nvfp4_f16_ocp_cm1_len = 31880;
const unsigned char matmul_id_subgroup_nvfp4_f16_ocp_cm1_data[] = "matmul_id_subgroup_nvfp4_f16_ocp_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm1_len = 32612;
const unsigned char matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm1_data[] = "matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f32_len = 33824;
const unsigned char matmul_id_subgroup_nvfp4_f32_data[] = "matmul_id_subgroup_nvfp4_f32";

const uint64_t matmul_id_subgroup_nvfp4_f32_cm1_len = 34496;
const unsigned char matmul_id_subgroup_nvfp4_f32_cm1_data[] = "matmul_id_subgroup_nvfp4_f32_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f32_dot2_len = 36676;
const unsigned char matmul_id_subgroup_nvfp4_f32_dot2_data[] = "matmul_id_subgroup_nvfp4_f32_dot2";

const uint64_t matmul_id_subgroup_nvfp4_f32_dot2_f16acc_len = 37344;
const unsigned char matmul_id_subgroup_nvfp4_f32_dot2_f16acc_data[] = "matmul_id_subgroup_nvfp4_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_nvfp4_f32_f16acc_len = 34144;
const unsigned char matmul_id_subgroup_nvfp4_f32_f16acc_data[] = "matmul_id_subgroup_nvfp4_f32_f16acc";

const uint64_t matmul_id_subgroup_nvfp4_f32_f16acc_cm1_len = 35276;
const unsigned char matmul_id_subgroup_nvfp4_f32_f16acc_cm1_data[] = "matmul_id_subgroup_nvfp4_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f32_fp32_len = 33228;
const unsigned char matmul_id_subgroup_nvfp4_f32_fp32_data[] = "matmul_id_subgroup_nvfp4_f32_fp32";

const uint64_t matmul_id_subgroup_nvfp4_f32_ocp_cm1_len = 31976;
const unsigned char matmul_id_subgroup_nvfp4_f32_ocp_cm1_data[] = "matmul_id_subgroup_nvfp4_f32_ocp_cm1";

const uint64_t matmul_id_subgroup_nvfp4_f32_ocp_f16acc_cm1_len = 32708;
const unsigned char matmul_id_subgroup_nvfp4_f32_ocp_f16acc_cm1_data[] = "matmul_id_subgroup_nvfp4_f32_ocp_f16acc_cm1";

const uint64_t matmul_id_subgroup_quant_f16_len = 64376;
const unsigned char matmul_id_subgroup_quant_f16_data[] = "matmul_id_subgroup_quant_f16";

const uint64_t matmul_id_subgroup_quant_f16_cm1_len = 79828;
const unsigned char matmul_id_subgroup_quant_f16_cm1_data[] = "matmul_id_subgroup_quant_f16_cm1";

const uint64_t matmul_id_subgroup_quant_f16_dot2_len = 82028;
const unsigned char matmul_id_subgroup_quant_f16_dot2_data[] = "matmul_id_subgroup_quant_f16_dot2";

const uint64_t matmul_id_subgroup_quant_f16_dot2_f16acc_len = 82696;
const unsigned char matmul_id_subgroup_quant_f16_dot2_f16acc_data[] = "matmul_id_subgroup_quant_f16_dot2_f16acc";

const uint64_t matmul_id_subgroup_quant_f16_f16acc_len = 64728;
const unsigned char matmul_id_subgroup_quant_f16_f16acc_data[] = "matmul_id_subgroup_quant_f16_f16acc";

const uint64_t matmul_id_subgroup_quant_f16_f16acc_cm1_len = 80560;
const unsigned char matmul_id_subgroup_quant_f16_f16acc_cm1_data[] = "matmul_id_subgroup_quant_f16_f16acc_cm1";

const uint64_t matmul_id_subgroup_quant_f16_fp32_len = 63312;
const unsigned char matmul_id_subgroup_quant_f16_fp32_data[] = "matmul_id_subgroup_quant_f16_fp32";

const uint64_t matmul_id_subgroup_quant_f32_len = 64456;
const unsigned char matmul_id_subgroup_quant_f32_data[] = "matmul_id_subgroup_quant_f32";

const uint64_t matmul_id_subgroup_quant_f32_cm1_len = 79924;
const unsigned char matmul_id_subgroup_quant_f32_cm1_data[] = "matmul_id_subgroup_quant_f32_cm1";

const uint64_t matmul_id_subgroup_quant_f32_dot2_len = 82124;
const unsigned char matmul_id_subgroup_quant_f32_dot2_data[] = "matmul_id_subgroup_quant_f32_dot2";

const uint64_t matmul_id_subgroup_quant_f32_dot2_f16acc_len = 82792;
const unsigned char matmul_id_subgroup_quant_f32_dot2_f16acc_data[] = "matmul_id_subgroup_quant_f32_dot2_f16acc";

const uint64_t matmul_id_subgroup_quant_f32_f16acc_len = 64808;
const unsigned char matmul_id_subgroup_quant_f32_f16acc_data[] = "matmul_id_subgroup_quant_f32_f16acc";

const uint64_t matmul_id_subgroup_quant_f32_f16acc_cm1_len = 80656;
const unsigned char matmul_id_subgroup_quant_f32_f16acc_cm1_data[] = "matmul_id_subgroup_quant_f32_f16acc_cm1";

const uint64_t matmul_id_subgroup_quant_f32_fp32_len = 63232;
const unsigned char matmul_id_subgroup_quant_f32_fp32_data[] = "matmul_id_subgroup_quant_f32_fp32";

const uint64_t matmul_iq1_m_f16_len = 36556;
const unsigned char matmul_iq1_m_f16_data[] = "matmul_iq1_m_f16";

const uint64_t matmul_iq1_m_f16_cm1_len = 48872;
const unsigned char matmul_iq1_m_f16_cm1_data[] = "matmul_iq1_m_f16_cm1";

const uint64_t matmul_iq1_m_f16_dot2_len = 47916;
const unsigned char matmul_iq1_m_f16_dot2_data[] = "matmul_iq1_m_f16_dot2";

const uint64_t matmul_iq1_m_f16_dot2_f16acc_len = 48584;
const unsigned char matmul_iq1_m_f16_dot2_f16acc_data[] = "matmul_iq1_m_f16_dot2_f16acc";

const uint64_t matmul_iq1_m_f16_f16acc_len = 36876;
const unsigned char matmul_iq1_m_f16_f16acc_data[] = "matmul_iq1_m_f16_f16acc";

const uint64_t matmul_iq1_m_f16_f16acc_cm1_len = 49696;
const unsigned char matmul_iq1_m_f16_f16acc_cm1_data[] = "matmul_iq1_m_f16_f16acc_cm1";

const uint64_t matmul_iq1_m_f16_fp32_len = 36084;
const unsigned char matmul_iq1_m_f16_fp32_data[] = "matmul_iq1_m_f16_fp32";

const uint64_t matmul_iq1_m_f32_len = 36636;
const unsigned char matmul_iq1_m_f32_data[] = "matmul_iq1_m_f32";

const uint64_t matmul_iq1_m_f32_cm1_len = 48968;
const unsigned char matmul_iq1_m_f32_cm1_data[] = "matmul_iq1_m_f32_cm1";

const uint64_t matmul_iq1_m_f32_dot2_len = 48012;
const unsigned char matmul_iq1_m_f32_dot2_data[] = "matmul_iq1_m_f32_dot2";

const uint64_t matmul_iq1_m_f32_dot2_f16acc_len = 48680;
const unsigned char matmul_iq1_m_f32_dot2_f16acc_data[] = "matmul_iq1_m_f32_dot2_f16acc";

const uint64_t matmul_iq1_m_f32_f16acc_len = 36956;
const unsigned char matmul_iq1_m_f32_f16acc_data[] = "matmul_iq1_m_f32_f16acc";

const uint64_t matmul_iq1_m_f32_f16acc_cm1_len = 49792;
const unsigned char matmul_iq1_m_f32_f16acc_cm1_data[] = "matmul_iq1_m_f32_f16acc_cm1";

const uint64_t matmul_iq1_m_f32_fp32_len = 35976;
const unsigned char matmul_iq1_m_f32_fp32_data[] = "matmul_iq1_m_f32_fp32";

const uint64_t matmul_iq1_s_f16_len = 35876;
const unsigned char matmul_iq1_s_f16_data[] = "matmul_iq1_s_f16";

const uint64_t matmul_iq1_s_f16_cm1_len = 47400;
const unsigned char matmul_iq1_s_f16_cm1_data[] = "matmul_iq1_s_f16_cm1";

const uint64_t matmul_iq1_s_f16_dot2_len = 46460;
const unsigned char matmul_iq1_s_f16_dot2_data[] = "matmul_iq1_s_f16_dot2";

const uint64_t matmul_iq1_s_f16_dot2_f16acc_len = 47112;
const unsigned char matmul_iq1_s_f16_dot2_f16acc_data[] = "matmul_iq1_s_f16_dot2_f16acc";

const uint64_t matmul_iq1_s_f16_f16acc_len = 36180;
const unsigned char matmul_iq1_s_f16_f16acc_data[] = "matmul_iq1_s_f16_f16acc";

const uint64_t matmul_iq1_s_f16_f16acc_cm1_len = 48224;
const unsigned char matmul_iq1_s_f16_f16acc_cm1_data[] = "matmul_iq1_s_f16_f16acc_cm1";

const uint64_t matmul_iq1_s_f16_fp32_len = 35404;
const unsigned char matmul_iq1_s_f16_fp32_data[] = "matmul_iq1_s_f16_fp32";

const uint64_t matmul_iq1_s_f32_len = 35972;
const unsigned char matmul_iq1_s_f32_data[] = "matmul_iq1_s_f32";

const uint64_t matmul_iq1_s_f32_cm1_len = 47512;
const unsigned char matmul_iq1_s_f32_cm1_data[] = "matmul_iq1_s_f32_cm1";

const uint64_t matmul_iq1_s_f32_dot2_len = 46572;
const unsigned char matmul_iq1_s_f32_dot2_data[] = "matmul_iq1_s_f32_dot2";

const uint64_t matmul_iq1_s_f32_dot2_f16acc_len = 47224;
const unsigned char matmul_iq1_s_f32_dot2_f16acc_data[] = "matmul_iq1_s_f32_dot2_f16acc";

const uint64_t matmul_iq1_s_f32_f16acc_len = 36276;
const unsigned char matmul_iq1_s_f32_f16acc_data[] = "matmul_iq1_s_f32_f16acc";

const uint64_t matmul_iq1_s_f32_f16acc_cm1_len = 48336;
const unsigned char matmul_iq1_s_f32_f16acc_cm1_data[] = "matmul_iq1_s_f32_f16acc_cm1";

const uint64_t matmul_iq1_s_f32_fp32_len = 35324;
const unsigned char matmul_iq1_s_f32_fp32_data[] = "matmul_iq1_s_f32_fp32";

const uint64_t matmul_iq2_s_f16_len = 42576;
const unsigned char matmul_iq2_s_f16_data[] = "matmul_iq2_s_f16";

const uint64_t matmul_iq2_s_f16_cm1_len = 55688;
const unsigned char matmul_iq2_s_f16_cm1_data[] = "matmul_iq2_s_f16_cm1";

const uint64_t matmul_iq2_s_f16_dot2_len = 54756;
const unsigned char matmul_iq2_s_f16_dot2_data[] = "matmul_iq2_s_f16_dot2";

const uint64_t matmul_iq2_s_f16_dot2_f16acc_len = 55392;
const unsigned char matmul_iq2_s_f16_dot2_f16acc_data[] = "matmul_iq2_s_f16_dot2_f16acc";

const uint64_t matmul_iq2_s_f16_f16acc_len = 42880;
const unsigned char matmul_iq2_s_f16_f16acc_data[] = "matmul_iq2_s_f16_f16acc";

const uint64_t matmul_iq2_s_f16_f16acc_cm1_len = 56496;
const unsigned char matmul_iq2_s_f16_f16acc_cm1_data[] = "matmul_iq2_s_f16_f16acc_cm1";

const uint64_t matmul_iq2_s_f16_fp32_len = 42072;
const unsigned char matmul_iq2_s_f16_fp32_data[] = "matmul_iq2_s_f16_fp32";

const uint64_t matmul_iq2_s_f32_len = 42656;
const unsigned char matmul_iq2_s_f32_data[] = "matmul_iq2_s_f32";

const uint64_t matmul_iq2_s_f32_cm1_len = 55784;
const unsigned char matmul_iq2_s_f32_cm1_data[] = "matmul_iq2_s_f32_cm1";

const uint64_t matmul_iq2_s_f32_dot2_len = 54852;
const unsigned char matmul_iq2_s_f32_dot2_data[] = "matmul_iq2_s_f32_dot2";

const uint64_t matmul_iq2_s_f32_dot2_f16acc_len = 55488;
const unsigned char matmul_iq2_s_f32_dot2_f16acc_data[] = "matmul_iq2_s_f32_dot2_f16acc";

const uint64_t matmul_iq2_s_f32_f16acc_len = 42960;
const unsigned char matmul_iq2_s_f32_f16acc_data[] = "matmul_iq2_s_f32_f16acc";

const uint64_t matmul_iq2_s_f32_f16acc_cm1_len = 56592;
const unsigned char matmul_iq2_s_f32_f16acc_cm1_data[] = "matmul_iq2_s_f32_f16acc_cm1";

const uint64_t matmul_iq2_s_f32_fp32_len = 41992;
const unsigned char matmul_iq2_s_f32_fp32_data[] = "matmul_iq2_s_f32_fp32";

const uint64_t matmul_iq2_xs_f16_len = 30168;
const unsigned char matmul_iq2_xs_f16_data[] = "matmul_iq2_xs_f16";

const uint64_t matmul_iq2_xs_f16_cm1_len = 43092;
const unsigned char matmul_iq2_xs_f16_cm1_data[] = "matmul_iq2_xs_f16_cm1";

const uint64_t matmul_iq2_xs_f16_dot2_len = 42160;
const unsigned char matmul_iq2_xs_f16_dot2_data[] = "matmul_iq2_xs_f16_dot2";

const uint64_t matmul_iq2_xs_f16_dot2_f16acc_len = 42796;
const unsigned char matmul_iq2_xs_f16_dot2_f16acc_data[] = "matmul_iq2_xs_f16_dot2_f16acc";

const uint64_t matmul_iq2_xs_f16_f16acc_len = 30472;
const unsigned char matmul_iq2_xs_f16_f16acc_data[] = "matmul_iq2_xs_f16_f16acc";

const uint64_t matmul_iq2_xs_f16_f16acc_cm1_len = 43900;
const unsigned char matmul_iq2_xs_f16_f16acc_cm1_data[] = "matmul_iq2_xs_f16_f16acc_cm1";

const uint64_t matmul_iq2_xs_f16_fp32_len = 29664;
const unsigned char matmul_iq2_xs_f16_fp32_data[] = "matmul_iq2_xs_f16_fp32";

const uint64_t matmul_iq2_xs_f32_len = 30248;
const unsigned char matmul_iq2_xs_f32_data[] = "matmul_iq2_xs_f32";

const uint64_t matmul_iq2_xs_f32_cm1_len = 43188;
const unsigned char matmul_iq2_xs_f32_cm1_data[] = "matmul_iq2_xs_f32_cm1";

const uint64_t matmul_iq2_xs_f32_dot2_len = 42256;
const unsigned char matmul_iq2_xs_f32_dot2_data[] = "matmul_iq2_xs_f32_dot2";

const uint64_t matmul_iq2_xs_f32_dot2_f16acc_len = 42892;
const unsigned char matmul_iq2_xs_f32_dot2_f16acc_data[] = "matmul_iq2_xs_f32_dot2_f16acc";

const uint64_t matmul_iq2_xs_f32_f16acc_len = 30552;
const unsigned char matmul_iq2_xs_f32_f16acc_data[] = "matmul_iq2_xs_f32_f16acc";

const uint64_t matmul_iq2_xs_f32_f16acc_cm1_len = 43996;
const unsigned char matmul_iq2_xs_f32_f16acc_cm1_data[] = "matmul_iq2_xs_f32_f16acc_cm1";

const uint64_t matmul_iq2_xs_f32_fp32_len = 29584;
const unsigned char matmul_iq2_xs_f32_fp32_data[] = "matmul_iq2_xs_f32_fp32";

const uint64_t matmul_iq2_xxs_f16_len = 24052;
const unsigned char matmul_iq2_xxs_f16_data[] = "matmul_iq2_xxs_f16";

const uint64_t matmul_iq2_xxs_f16_cm1_len = 37072;
const unsigned char matmul_iq2_xxs_f16_cm1_data[] = "matmul_iq2_xxs_f16_cm1";

const uint64_t matmul_iq2_xxs_f16_dot2_len = 36140;
const unsigned char matmul_iq2_xxs_f16_dot2_data[] = "matmul_iq2_xxs_f16_dot2";

const uint64_t matmul_iq2_xxs_f16_dot2_f16acc_len = 36776;
const unsigned char matmul_iq2_xxs_f16_dot2_f16acc_data[] = "matmul_iq2_xxs_f16_dot2_f16acc";

const uint64_t matmul_iq2_xxs_f16_f16acc_len = 24356;
const unsigned char matmul_iq2_xxs_f16_f16acc_data[] = "matmul_iq2_xxs_f16_f16acc";

const uint64_t matmul_iq2_xxs_f16_f16acc_cm1_len = 37880;
const unsigned char matmul_iq2_xxs_f16_f16acc_cm1_data[] = "matmul_iq2_xxs_f16_f16acc_cm1";

const uint64_t matmul_iq2_xxs_f16_fp32_len = 23548;
const unsigned char matmul_iq2_xxs_f16_fp32_data[] = "matmul_iq2_xxs_f16_fp32";

const uint64_t matmul_iq2_xxs_f32_len = 24132;
const unsigned char matmul_iq2_xxs_f32_data[] = "matmul_iq2_xxs_f32";

const uint64_t matmul_iq2_xxs_f32_cm1_len = 37168;
const unsigned char matmul_iq2_xxs_f32_cm1_data[] = "matmul_iq2_xxs_f32_cm1";

const uint64_t matmul_iq2_xxs_f32_dot2_len = 36236;
const unsigned char matmul_iq2_xxs_f32_dot2_data[] = "matmul_iq2_xxs_f32_dot2";

const uint64_t matmul_iq2_xxs_f32_dot2_f16acc_len = 36872;
const unsigned char matmul_iq2_xxs_f32_dot2_f16acc_data[] = "matmul_iq2_xxs_f32_dot2_f16acc";

const uint64_t matmul_iq2_xxs_f32_f16acc_len = 24436;
const unsigned char matmul_iq2_xxs_f32_f16acc_data[] = "matmul_iq2_xxs_f32_f16acc";

const uint64_t matmul_iq2_xxs_f32_f16acc_cm1_len = 37976;
const unsigned char matmul_iq2_xxs_f32_f16acc_cm1_data[] = "matmul_iq2_xxs_f32_f16acc_cm1";

const uint64_t matmul_iq2_xxs_f32_fp32_len = 23468;
const unsigned char matmul_iq2_xxs_f32_fp32_data[] = "matmul_iq2_xxs_f32_fp32";

const uint64_t matmul_iq3_s_f16_len = 25848;
const unsigned char matmul_iq3_s_f16_data[] = "matmul_iq3_s_f16";

const uint64_t matmul_iq3_s_f16_cm1_len = 38652;
const unsigned char matmul_iq3_s_f16_cm1_data[] = "matmul_iq3_s_f16_cm1";

const uint64_t matmul_iq3_s_f16_dot2_len = 37720;
const unsigned char matmul_iq3_s_f16_dot2_data[] = "matmul_iq3_s_f16_dot2";

const uint64_t matmul_iq3_s_f16_dot2_f16acc_len = 38372;
const unsigned char matmul_iq3_s_f16_dot2_f16acc_data[] = "matmul_iq3_s_f16_dot2_f16acc";

const uint64_t matmul_iq3_s_f16_f16acc_len = 26152;
const unsigned char matmul_iq3_s_f16_f16acc_data[] = "matmul_iq3_s_f16_f16acc";

const uint64_t matmul_iq3_s_f16_f16acc_cm1_len = 39476;
const unsigned char matmul_iq3_s_f16_f16acc_cm1_data[] = "matmul_iq3_s_f16_f16acc_cm1";

const uint64_t matmul_iq3_s_f16_fp32_len = 25408;
const unsigned char matmul_iq3_s_f16_fp32_data[] = "matmul_iq3_s_f16_fp32";

const uint64_t matmul_iq3_s_f32_len = 25928;
const unsigned char matmul_iq3_s_f32_data[] = "matmul_iq3_s_f32";

const uint64_t matmul_iq3_s_f32_cm1_len = 38748;
const unsigned char matmul_iq3_s_f32_cm1_data[] = "matmul_iq3_s_f32_cm1";

const uint64_t matmul_iq3_s_f32_dot2_len = 37816;
const unsigned char matmul_iq3_s_f32_dot2_data[] = "matmul_iq3_s_f32_dot2";

const uint64_t matmul_iq3_s_f32_dot2_f16acc_len = 38468;
const unsigned char matmul_iq3_s_f32_dot2_f16acc_data[] = "matmul_iq3_s_f32_dot2_f16acc";

const uint64_t matmul_iq3_s_f32_f16acc_len = 26232;
const unsigned char matmul_iq3_s_f32_f16acc_data[] = "matmul_iq3_s_f32_f16acc";

const uint64_t matmul_iq3_s_f32_f16acc_cm1_len = 39572;
const unsigned char matmul_iq3_s_f32_f16acc_cm1_data[] = "matmul_iq3_s_f32_f16acc_cm1";

const uint64_t matmul_iq3_s_f32_fp32_len = 25328;
const unsigned char matmul_iq3_s_f32_fp32_data[] = "matmul_iq3_s_f32_fp32";

const uint64_t matmul_iq3_xxs_f16_len = 20832;
const unsigned char matmul_iq3_xxs_f16_data[] = "matmul_iq3_xxs_f16";

const uint64_t matmul_iq3_xxs_f16_cm1_len = 32756;
const unsigned char matmul_iq3_xxs_f16_cm1_data[] = "matmul_iq3_xxs_f16_cm1";

const uint64_t matmul_iq3_xxs_f16_dot2_len = 31824;
const unsigned char matmul_iq3_xxs_f16_dot2_data[] = "matmul_iq3_xxs_f16_dot2";

const uint64_t matmul_iq3_xxs_f16_dot2_f16acc_len = 32476;
const unsigned char matmul_iq3_xxs_f16_dot2_f16acc_data[] = "matmul_iq3_xxs_f16_dot2_f16acc";

const uint64_t matmul_iq3_xxs_f16_f16acc_len = 21136;
const unsigned char matmul_iq3_xxs_f16_f16acc_data[] = "matmul_iq3_xxs_f16_f16acc";

const uint64_t matmul_iq3_xxs_f16_f16acc_cm1_len = 33580;
const unsigned char matmul_iq3_xxs_f16_f16acc_cm1_data[] = "matmul_iq3_xxs_f16_f16acc_cm1";

const uint64_t matmul_iq3_xxs_f16_fp32_len = 20392;
const unsigned char matmul_iq3_xxs_f16_fp32_data[] = "matmul_iq3_xxs_f16_fp32";

const uint64_t matmul_iq3_xxs_f32_len = 20912;
const unsigned char matmul_iq3_xxs_f32_data[] = "matmul_iq3_xxs_f32";

const uint64_t matmul_iq3_xxs_f32_cm1_len = 32852;
const unsigned char matmul_iq3_xxs_f32_cm1_data[] = "matmul_iq3_xxs_f32_cm1";

const uint64_t matmul_iq3_xxs_f32_dot2_len = 31920;
const unsigned char matmul_iq3_xxs_f32_dot2_data[] = "matmul_iq3_xxs_f32_dot2";

const uint64_t matmul_iq3_xxs_f32_dot2_f16acc_len = 32572;
const unsigned char matmul_iq3_xxs_f32_dot2_f16acc_data[] = "matmul_iq3_xxs_f32_dot2_f16acc";

const uint64_t matmul_iq3_xxs_f32_f16acc_len = 21216;
const unsigned char matmul_iq3_xxs_f32_f16acc_data[] = "matmul_iq3_xxs_f32_f16acc";

const uint64_t matmul_iq3_xxs_f32_f16acc_cm1_len = 33676;
const unsigned char matmul_iq3_xxs_f32_f16acc_cm1_data[] = "matmul_iq3_xxs_f32_f16acc_cm1";

const uint64_t matmul_iq3_xxs_f32_fp32_len = 20312;
const unsigned char matmul_iq3_xxs_f32_fp32_data[] = "matmul_iq3_xxs_f32_fp32";

const uint64_t matmul_iq4_nl_f16_len = 14168;
const unsigned char matmul_iq4_nl_f16_data[] = "matmul_iq4_nl_f16";

const uint64_t matmul_iq4_nl_f16_cm1_len = 25572;
const unsigned char matmul_iq4_nl_f16_cm1_data[] = "matmul_iq4_nl_f16_cm1";

const uint64_t matmul_iq4_nl_f16_dot2_len = 24632;
const unsigned char matmul_iq4_nl_f16_dot2_data[] = "matmul_iq4_nl_f16_dot2";

const uint64_t matmul_iq4_nl_f16_dot2_f16acc_len = 25252;
const unsigned char matmul_iq4_nl_f16_dot2_f16acc_data[] = "matmul_iq4_nl_f16_dot2_f16acc";

const uint64_t matmul_iq4_nl_f16_f16acc_len = 14472;
const unsigned char matmul_iq4_nl_f16_f16acc_data[] = "matmul_iq4_nl_f16_f16acc";

const uint64_t matmul_iq4_nl_f16_f16acc_cm1_len = 26364;
const unsigned char matmul_iq4_nl_f16_f16acc_cm1_data[] = "matmul_iq4_nl_f16_f16acc_cm1";

const uint64_t matmul_iq4_nl_f16_fp32_len = 13824;
const unsigned char matmul_iq4_nl_f16_fp32_data[] = "matmul_iq4_nl_f16_fp32";

const uint64_t matmul_iq4_nl_f32_len = 14264;
const unsigned char matmul_iq4_nl_f32_data[] = "matmul_iq4_nl_f32";

const uint64_t matmul_iq4_nl_f32_cm1_len = 25684;
const unsigned char matmul_iq4_nl_f32_cm1_data[] = "matmul_iq4_nl_f32_cm1";

const uint64_t matmul_iq4_nl_f32_dot2_len = 24744;
const unsigned char matmul_iq4_nl_f32_dot2_data[] = "matmul_iq4_nl_f32_dot2";

const uint64_t matmul_iq4_nl_f32_dot2_f16acc_len = 25364;
const unsigned char matmul_iq4_nl_f32_dot2_f16acc_data[] = "matmul_iq4_nl_f32_dot2_f16acc";

const uint64_t matmul_iq4_nl_f32_f16acc_len = 14568;
const unsigned char matmul_iq4_nl_f32_f16acc_data[] = "matmul_iq4_nl_f32_f16acc";

const uint64_t matmul_iq4_nl_f32_f16acc_cm1_len = 26476;
const unsigned char matmul_iq4_nl_f32_f16acc_cm1_data[] = "matmul_iq4_nl_f32_f16acc_cm1";

const uint64_t matmul_iq4_nl_f32_fp32_len = 13744;
const unsigned char matmul_iq4_nl_f32_fp32_data[] = "matmul_iq4_nl_f32_fp32";

const uint64_t matmul_iq4_xs_f16_len = 16128;
const unsigned char matmul_iq4_xs_f16_data[] = "matmul_iq4_xs_f16";

const uint64_t matmul_iq4_xs_f16_cm1_len = 28868;
const unsigned char matmul_iq4_xs_f16_cm1_data[] = "matmul_iq4_xs_f16_cm1";

const uint64_t matmul_iq4_xs_f16_dot2_len = 27864;
const unsigned char matmul_iq4_xs_f16_dot2_data[] = "matmul_iq4_xs_f16_dot2";

const uint64_t matmul_iq4_xs_f16_dot2_f16acc_len = 28532;
const unsigned char matmul_iq4_xs_f16_dot2_f16acc_data[] = "matmul_iq4_xs_f16_dot2_f16acc";

const uint64_t matmul_iq4_xs_f16_f16acc_len = 16448;
const unsigned char matmul_iq4_xs_f16_f16acc_data[] = "matmul_iq4_xs_f16_f16acc";

const uint64_t matmul_iq4_xs_f16_f16acc_cm1_len = 29676;
const unsigned char matmul_iq4_xs_f16_f16acc_cm1_data[] = "matmul_iq4_xs_f16_f16acc_cm1";

const uint64_t matmul_iq4_xs_f16_fp32_len = 15560;
const unsigned char matmul_iq4_xs_f16_fp32_data[] = "matmul_iq4_xs_f16_fp32";

const uint64_t matmul_iq4_xs_f32_len = 16208;
const unsigned char matmul_iq4_xs_f32_data[] = "matmul_iq4_xs_f32";

const uint64_t matmul_iq4_xs_f32_cm1_len = 28964;
const unsigned char matmul_iq4_xs_f32_cm1_data[] = "matmul_iq4_xs_f32_cm1";

const uint64_t matmul_iq4_xs_f32_dot2_len = 27960;
const unsigned char matmul_iq4_xs_f32_dot2_data[] = "matmul_iq4_xs_f32_dot2";

const uint64_t matmul_iq4_xs_f32_dot2_f16acc_len = 28628;
const unsigned char matmul_iq4_xs_f32_dot2_f16acc_data[] = "matmul_iq4_xs_f32_dot2_f16acc";

const uint64_t matmul_iq4_xs_f32_f16acc_len = 16528;
const unsigned char matmul_iq4_xs_f32_f16acc_data[] = "matmul_iq4_xs_f32_f16acc";

const uint64_t matmul_iq4_xs_f32_f16acc_cm1_len = 29772;
const unsigned char matmul_iq4_xs_f32_f16acc_cm1_data[] = "matmul_iq4_xs_f32_f16acc_cm1";

const uint64_t matmul_iq4_xs_f32_fp32_len = 15480;
const unsigned char matmul_iq4_xs_f32_fp32_data[] = "matmul_iq4_xs_f32_fp32";

const uint64_t matmul_mxfp4_f16_len = 14652;
const unsigned char matmul_mxfp4_f16_data[] = "matmul_mxfp4_f16";

const uint64_t matmul_mxfp4_f16_cm1_len = 26056;
const unsigned char matmul_mxfp4_f16_cm1_data[] = "matmul_mxfp4_f16_cm1";

const uint64_t matmul_mxfp4_f16_dot2_len = 25100;
const unsigned char matmul_mxfp4_f16_dot2_data[] = "matmul_mxfp4_f16_dot2";

const uint64_t matmul_mxfp4_f16_dot2_f16acc_len = 25752;
const unsigned char matmul_mxfp4_f16_dot2_f16acc_data[] = "matmul_mxfp4_f16_dot2_f16acc";

const uint64_t matmul_mxfp4_f16_f16acc_len = 14956;
const unsigned char matmul_mxfp4_f16_f16acc_data[] = "matmul_mxfp4_f16_f16acc";

const uint64_t matmul_mxfp4_f16_f16acc_cm1_len = 26880;
const unsigned char matmul_mxfp4_f16_f16acc_cm1_data[] = "matmul_mxfp4_f16_f16acc_cm1";

const uint64_t matmul_mxfp4_f16_fp32_len = 14228;
const unsigned char matmul_mxfp4_f16_fp32_data[] = "matmul_mxfp4_f16_fp32";

const uint64_t matmul_mxfp4_f16_ocp_cm1_len = 24704;
const unsigned char matmul_mxfp4_f16_ocp_cm1_data[] = "matmul_mxfp4_f16_ocp_cm1";

const uint64_t matmul_mxfp4_f16_ocp_f16acc_cm1_len = 25528;
const unsigned char matmul_mxfp4_f16_ocp_f16acc_cm1_data[] = "matmul_mxfp4_f16_ocp_f16acc_cm1";

const uint64_t matmul_mxfp4_f32_len = 14724;
const unsigned char matmul_mxfp4_f32_data[] = "matmul_mxfp4_f32";

const uint64_t matmul_mxfp4_f32_cm1_len = 26144;
const unsigned char matmul_mxfp4_f32_cm1_data[] = "matmul_mxfp4_f32_cm1";

const uint64_t matmul_mxfp4_f32_dot2_len = 25188;
const unsigned char matmul_mxfp4_f32_dot2_data[] = "matmul_mxfp4_f32_dot2";

const uint64_t matmul_mxfp4_f32_dot2_f16acc_len = 25840;
const unsigned char matmul_mxfp4_f32_dot2_f16acc_data[] = "matmul_mxfp4_f32_dot2_f16acc";

const uint64_t matmul_mxfp4_f32_f16acc_len = 15028;
const unsigned char matmul_mxfp4_f32_f16acc_data[] = "matmul_mxfp4_f32_f16acc";

const uint64_t matmul_mxfp4_f32_f16acc_cm1_len = 26968;
const unsigned char matmul_mxfp4_f32_f16acc_cm1_data[] = "matmul_mxfp4_f32_f16acc_cm1";

const uint64_t matmul_mxfp4_f32_fp32_len = 14112;
const unsigned char matmul_mxfp4_f32_fp32_data[] = "matmul_mxfp4_f32_fp32";

const uint64_t matmul_mxfp4_f32_ocp_cm1_len = 24792;
const unsigned char matmul_mxfp4_f32_ocp_cm1_data[] = "matmul_mxfp4_f32_ocp_cm1";

const uint64_t matmul_mxfp4_f32_ocp_f16acc_cm1_len = 25616;
const unsigned char matmul_mxfp4_f32_ocp_f16acc_cm1_data[] = "matmul_mxfp4_f32_ocp_f16acc_cm1";

const uint64_t matmul_nvfp4_f16_len = 15468;
const unsigned char matmul_nvfp4_f16_data[] = "matmul_nvfp4_f16";

const uint64_t matmul_nvfp4_f16_cm1_len = 28216;
const unsigned char matmul_nvfp4_f16_cm1_data[] = "matmul_nvfp4_f16_cm1";

const uint64_t matmul_nvfp4_f16_dot2_len = 27260;
const unsigned char matmul_nvfp4_f16_dot2_data[] = "matmul_nvfp4_f16_dot2";

const uint64_t matmul_nvfp4_f16_dot2_f16acc_len = 27928;
const unsigned char matmul_nvfp4_f16_dot2_f16acc_data[] = "matmul_nvfp4_f16_dot2_f16acc";

const uint64_t matmul_nvfp4_f16_f16acc_len = 15788;
const unsigned char matmul_nvfp4_f16_f16acc_data[] = "matmul_nvfp4_f16_f16acc";

const uint64_t matmul_nvfp4_f16_f16acc_cm1_len = 29072;
const unsigned char matmul_nvfp4_f16_f16acc_cm1_data[] = "matmul_nvfp4_f16_f16acc_cm1";

const uint64_t matmul_nvfp4_f16_fp32_len = 15044;
const unsigned char matmul_nvfp4_f16_fp32_data[] = "matmul_nvfp4_f16_fp32";

const uint64_t matmul_nvfp4_f16_ocp_cm1_len = 25628;
const unsigned char matmul_nvfp4_f16_ocp_cm1_data[] = "matmul_nvfp4_f16_ocp_cm1";

const uint64_t matmul_nvfp4_f16_ocp_f16acc_cm1_len = 26436;
const unsigned char matmul_nvfp4_f16_ocp_f16acc_cm1_data[] = "matmul_nvfp4_f16_ocp_f16acc_cm1";

const uint64_t matmul_nvfp4_f32_len = 15548;
const unsigned char matmul_nvfp4_f32_data[] = "matmul_nvfp4_f32";

const uint64_t matmul_nvfp4_f32_cm1_len = 28312;
const unsigned char matmul_nvfp4_f32_cm1_data[] = "matmul_nvfp4_f32_cm1";

const uint64_t matmul_nvfp4_f32_dot2_len = 27356;
const unsigned char matmul_nvfp4_f32_dot2_data[] = "matmul_nvfp4_f32_dot2";

const uint64_t matmul_nvfp4_f32_dot2_f16acc_len = 28024;
const unsigned char matmul_nvfp4_f32_dot2_f16acc_data[] = "matmul_nvfp4_f32_dot2_f16acc";

const uint64_t matmul_nvfp4_f32_f16acc_len = 15868;
const unsigned char matmul_nvfp4_f32_f16acc_data[] = "matmul_nvfp4_f32_f16acc";

const uint64_t matmul_nvfp4_f32_f16acc_cm1_len = 29168;
const unsigned char matmul_nvfp4_f32_f16acc_cm1_data[] = "matmul_nvfp4_f32_f16acc_cm1";

const uint64_t matmul_nvfp4_f32_fp32_len = 14936;
const unsigned char matmul_nvfp4_f32_fp32_data[] = "matmul_nvfp4_f32_fp32";

const uint64_t matmul_nvfp4_f32_ocp_cm1_len = 25724;
const unsigned char matmul_nvfp4_f32_ocp_cm1_data[] = "matmul_nvfp4_f32_ocp_cm1";

const uint64_t matmul_nvfp4_f32_ocp_f16acc_cm1_len = 26532;
const unsigned char matmul_nvfp4_f32_ocp_f16acc_cm1_data[] = "matmul_nvfp4_f32_ocp_f16acc_cm1";

const uint64_t matmul_quant_f16_len = 46112;
const unsigned char matmul_quant_f16_data[] = "matmul_quant_f16";

const uint64_t matmul_quant_f16_cm1_len = 73592;
const unsigned char matmul_quant_f16_cm1_data[] = "matmul_quant_f16_cm1";

const uint64_t matmul_quant_f16_dot2_len = 72656;
const unsigned char matmul_quant_f16_dot2_data[] = "matmul_quant_f16_dot2";

const uint64_t matmul_quant_f16_dot2_f16acc_len = 73324;
const unsigned char matmul_quant_f16_dot2_f16acc_data[] = "matmul_quant_f16_dot2_f16acc";

const uint64_t matmul_quant_f16_f16acc_len = 46464;
const unsigned char matmul_quant_f16_f16acc_data[] = "matmul_quant_f16_f16acc";

const uint64_t matmul_quant_f16_f16acc_cm1_len = 74400;
const unsigned char matmul_quant_f16_f16acc_cm1_data[] = "matmul_quant_f16_f16acc_cm1";

const uint64_t matmul_quant_f16_fp32_len = 45048;
const unsigned char matmul_quant_f16_fp32_data[] = "matmul_quant_f16_fp32";

const uint64_t matmul_quant_f32_len = 46192;
const unsigned char matmul_quant_f32_data[] = "matmul_quant_f32";

const uint64_t matmul_quant_f32_cm1_len = 73688;
const unsigned char matmul_quant_f32_cm1_data[] = "matmul_quant_f32_cm1";

const uint64_t matmul_quant_f32_dot2_len = 72752;
const unsigned char matmul_quant_f32_dot2_data[] = "matmul_quant_f32_dot2";

const uint64_t matmul_quant_f32_dot2_f16acc_len = 73420;
const unsigned char matmul_quant_f32_dot2_f16acc_data[] = "matmul_quant_f32_dot2_f16acc";

const uint64_t matmul_quant_f32_f16acc_len = 46544;
const unsigned char matmul_quant_f32_f16acc_data[] = "matmul_quant_f32_f16acc";

const uint64_t matmul_quant_f32_f16acc_cm1_len = 74496;
const unsigned char matmul_quant_f32_f16acc_cm1_data[] = "matmul_quant_f32_f16acc_cm1";

const uint64_t matmul_quant_f32_fp32_len = 44968;
const unsigned char matmul_quant_f32_fp32_data[] = "matmul_quant_f32_fp32";


const uint64_t matmul_bf16_cm2_len = 20136;
const unsigned char matmul_bf16_cm2_data[] = "matmul_bf16_cm2";

const uint64_t matmul_bf16_f16acc_cm2_len = 22024;
const unsigned char matmul_bf16_f16acc_cm2_data[] = "matmul_bf16_f16acc_cm2";

const uint64_t matmul_f16_cm2_len = 15112;
const unsigned char matmul_f16_cm2_data[] = "matmul_f16_cm2";

const uint64_t matmul_f16_f16acc_cm2_len = 16408;
const unsigned char matmul_f16_f16acc_cm2_data[] = "matmul_f16_f16acc_cm2";

const uint64_t matmul_f32_f16_cm2_len = 15112;
const unsigned char matmul_f32_f16_cm2_data[] = "matmul_f32_f16_cm2";

const uint64_t matmul_f32_f16_f16acc_cm2_len = 16408;
const unsigned char matmul_f32_f16_f16acc_cm2_data[] = "matmul_f32_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_bf16_cm2_len = 27592;
const unsigned char matmul_id_subgroup_bf16_cm2_data[] = "matmul_id_subgroup_bf16_cm2";

const uint64_t matmul_id_subgroup_bf16_f16acc_cm2_len = 29056;
const unsigned char matmul_id_subgroup_bf16_f16acc_cm2_data[] = "matmul_id_subgroup_bf16_f16acc_cm2";

const uint64_t matmul_id_subgroup_f16_cm2_len = 37420;
const unsigned char matmul_id_subgroup_f16_cm2_data[] = "matmul_id_subgroup_f16_cm2";

const uint64_t matmul_id_subgroup_f16_f16acc_cm2_len = 38484;
const unsigned char matmul_id_subgroup_f16_f16acc_cm2_data[] = "matmul_id_subgroup_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_f32_f16_cm2_len = 37420;
const unsigned char matmul_id_subgroup_f32_f16_cm2_data[] = "matmul_id_subgroup_f32_f16_cm2";

const uint64_t matmul_id_subgroup_f32_f16_f16acc_cm2_len = 38484;
const unsigned char matmul_id_subgroup_f32_f16_f16acc_cm2_data[] = "matmul_id_subgroup_f32_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq1_m_f16_cm2_len = 64264;
const unsigned char matmul_id_subgroup_iq1_m_f16_cm2_data[] = "matmul_id_subgroup_iq1_m_f16_cm2";

const uint64_t matmul_id_subgroup_iq1_m_f16_f16acc_cm2_len = 65328;
const unsigned char matmul_id_subgroup_iq1_m_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq1_m_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq1_s_f16_cm2_len = 62572;
const unsigned char matmul_id_subgroup_iq1_s_f16_cm2_data[] = "matmul_id_subgroup_iq1_s_f16_cm2";

const uint64_t matmul_id_subgroup_iq1_s_f16_f16acc_cm2_len = 63636;
const unsigned char matmul_id_subgroup_iq1_s_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq1_s_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq2_s_f16_cm2_len = 69268;
const unsigned char matmul_id_subgroup_iq2_s_f16_cm2_data[] = "matmul_id_subgroup_iq2_s_f16_cm2";

const uint64_t matmul_id_subgroup_iq2_s_f16_f16acc_cm2_len = 70332;
const unsigned char matmul_id_subgroup_iq2_s_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq2_s_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq2_xs_f16_cm2_len = 56436;
const unsigned char matmul_id_subgroup_iq2_xs_f16_cm2_data[] = "matmul_id_subgroup_iq2_xs_f16_cm2";

const uint64_t matmul_id_subgroup_iq2_xs_f16_f16acc_cm2_len = 57500;
const unsigned char matmul_id_subgroup_iq2_xs_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq2_xs_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_cm2_len = 50600;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_cm2_data[] = "matmul_id_subgroup_iq2_xxs_f16_cm2";

const uint64_t matmul_id_subgroup_iq2_xxs_f16_f16acc_cm2_len = 51664;
const unsigned char matmul_id_subgroup_iq2_xxs_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq2_xxs_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq3_s_f16_cm2_len = 53416;
const unsigned char matmul_id_subgroup_iq3_s_f16_cm2_data[] = "matmul_id_subgroup_iq3_s_f16_cm2";

const uint64_t matmul_id_subgroup_iq3_s_f16_f16acc_cm2_len = 54480;
const unsigned char matmul_id_subgroup_iq3_s_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq3_s_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_cm2_len = 48256;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_cm2_data[] = "matmul_id_subgroup_iq3_xxs_f16_cm2";

const uint64_t matmul_id_subgroup_iq3_xxs_f16_f16acc_cm2_len = 49320;
const unsigned char matmul_id_subgroup_iq3_xxs_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq3_xxs_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq4_nl_f16_cm2_len = 41296;
const unsigned char matmul_id_subgroup_iq4_nl_f16_cm2_data[] = "matmul_id_subgroup_iq4_nl_f16_cm2";

const uint64_t matmul_id_subgroup_iq4_nl_f16_f16acc_cm2_len = 42360;
const unsigned char matmul_id_subgroup_iq4_nl_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq4_nl_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_iq4_xs_f16_cm2_len = 42516;
const unsigned char matmul_id_subgroup_iq4_xs_f16_cm2_data[] = "matmul_id_subgroup_iq4_xs_f16_cm2";

const uint64_t matmul_id_subgroup_iq4_xs_f16_f16acc_cm2_len = 43580;
const unsigned char matmul_id_subgroup_iq4_xs_f16_f16acc_cm2_data[] = "matmul_id_subgroup_iq4_xs_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_mxfp4_f16_cm2_len = 41728;
const unsigned char matmul_id_subgroup_mxfp4_f16_cm2_data[] = "matmul_id_subgroup_mxfp4_f16_cm2";

const uint64_t matmul_id_subgroup_mxfp4_f16_f16acc_cm2_len = 42792;
const unsigned char matmul_id_subgroup_mxfp4_f16_f16acc_cm2_data[] = "matmul_id_subgroup_mxfp4_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_mxfp4_f16_ocp_cm2_len = 40176;
const unsigned char matmul_id_subgroup_mxfp4_f16_ocp_cm2_data[] = "matmul_id_subgroup_mxfp4_f16_ocp_cm2";

const uint64_t matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm2_len = 41240;
const unsigned char matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm2_data[] = "matmul_id_subgroup_mxfp4_f16_ocp_f16acc_cm2";

const uint64_t matmul_id_subgroup_nvfp4_f16_cm2_len = 42860;
const unsigned char matmul_id_subgroup_nvfp4_f16_cm2_data[] = "matmul_id_subgroup_nvfp4_f16_cm2";

const uint64_t matmul_id_subgroup_nvfp4_f16_f16acc_cm2_len = 43940;
const unsigned char matmul_id_subgroup_nvfp4_f16_f16acc_cm2_data[] = "matmul_id_subgroup_nvfp4_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_nvfp4_f16_ocp_cm2_len = 40688;
const unsigned char matmul_id_subgroup_nvfp4_f16_ocp_cm2_data[] = "matmul_id_subgroup_nvfp4_f16_ocp_cm2";

const uint64_t matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm2_len = 41752;
const unsigned char matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm2_data[] = "matmul_id_subgroup_nvfp4_f16_ocp_f16acc_cm2";

const uint64_t matmul_id_subgroup_q4_k_f16_cm2_len = 50604;
const unsigned char matmul_id_subgroup_q4_k_f16_cm2_data[] = "matmul_id_subgroup_q4_k_f16_cm2";

const uint64_t matmul_id_subgroup_q4_k_f16_f16acc_cm2_len = 51668;
const unsigned char matmul_id_subgroup_q4_k_f16_f16acc_cm2_data[] = "matmul_id_subgroup_q4_k_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_q5_k_f16_cm2_len = 51304;
const unsigned char matmul_id_subgroup_q5_k_f16_cm2_data[] = "matmul_id_subgroup_q5_k_f16_cm2";

const uint64_t matmul_id_subgroup_q5_k_f16_f16acc_cm2_len = 52368;
const unsigned char matmul_id_subgroup_q5_k_f16_f16acc_cm2_data[] = "matmul_id_subgroup_q5_k_f16_f16acc_cm2";

const uint64_t matmul_id_subgroup_quant_f16_cm2_len = 75352;
const unsigned char matmul_id_subgroup_quant_f16_cm2_data[] = "matmul_id_subgroup_quant_f16_cm2";

const uint64_t matmul_id_subgroup_quant_f16_f16acc_cm2_len = 76400;
const unsigned char matmul_id_subgroup_quant_f16_f16acc_cm2_data[] = "matmul_id_subgroup_quant_f16_f16acc_cm2";

const uint64_t matmul_iq1_m_f16_cm2_len = 41784;
const unsigned char matmul_iq1_m_f16_cm2_data[] = "matmul_iq1_m_f16_cm2";

const uint64_t matmul_iq1_m_f16_f16acc_cm2_len = 43064;
const unsigned char matmul_iq1_m_f16_f16acc_cm2_data[] = "matmul_iq1_m_f16_f16acc_cm2";

const uint64_t matmul_iq1_s_f16_cm2_len = 40060;
const unsigned char matmul_iq1_s_f16_cm2_data[] = "matmul_iq1_s_f16_cm2";

const uint64_t matmul_iq1_s_f16_f16acc_cm2_len = 41340;
const unsigned char matmul_iq1_s_f16_f16acc_cm2_data[] = "matmul_iq1_s_f16_f16acc_cm2";

const uint64_t matmul_iq2_s_f16_cm2_len = 46700;
const unsigned char matmul_iq2_s_f16_cm2_data[] = "matmul_iq2_s_f16_cm2";

const uint64_t matmul_iq2_s_f16_f16acc_cm2_len = 47996;
const unsigned char matmul_iq2_s_f16_f16acc_cm2_data[] = "matmul_iq2_s_f16_f16acc_cm2";

const uint64_t matmul_iq2_xs_f16_cm2_len = 33924;
const unsigned char matmul_iq2_xs_f16_cm2_data[] = "matmul_iq2_xs_f16_cm2";

const uint64_t matmul_iq2_xs_f16_f16acc_cm2_len = 35204;
const unsigned char matmul_iq2_xs_f16_f16acc_cm2_data[] = "matmul_iq2_xs_f16_f16acc_cm2";

const uint64_t matmul_iq2_xxs_f16_cm2_len = 28072;
const unsigned char matmul_iq2_xxs_f16_cm2_data[] = "matmul_iq2_xxs_f16_cm2";

const uint64_t matmul_iq2_xxs_f16_f16acc_cm2_len = 29352;
const unsigned char matmul_iq2_xxs_f16_f16acc_cm2_data[] = "matmul_iq2_xxs_f16_f16acc_cm2";

const uint64_t matmul_iq3_s_f16_cm2_len = 30880;
const unsigned char matmul_iq3_s_f16_cm2_data[] = "matmul_iq3_s_f16_cm2";

const uint64_t matmul_iq3_s_f16_f16acc_cm2_len = 32176;
const unsigned char matmul_iq3_s_f16_f16acc_cm2_data[] = "matmul_iq3_s_f16_f16acc_cm2";

const uint64_t matmul_iq3_xxs_f16_cm2_len = 25728;
const unsigned char matmul_iq3_xxs_f16_cm2_data[] = "matmul_iq3_xxs_f16_cm2";

const uint64_t matmul_iq3_xxs_f16_f16acc_cm2_len = 27024;
const unsigned char matmul_iq3_xxs_f16_f16acc_cm2_data[] = "matmul_iq3_xxs_f16_f16acc_cm2";

const uint64_t matmul_iq4_nl_f16_cm2_len = 18808;
const unsigned char matmul_iq4_nl_f16_cm2_data[] = "matmul_iq4_nl_f16_cm2";

const uint64_t matmul_iq4_nl_f16_f16acc_cm2_len = 20088;
const unsigned char matmul_iq4_nl_f16_f16acc_cm2_data[] = "matmul_iq4_nl_f16_f16acc_cm2";

const uint64_t matmul_iq4_xs_f16_cm2_len = 20004;
const unsigned char matmul_iq4_xs_f16_cm2_data[] = "matmul_iq4_xs_f16_cm2";

const uint64_t matmul_iq4_xs_f16_f16acc_cm2_len = 21284;
const unsigned char matmul_iq4_xs_f16_f16acc_cm2_data[] = "matmul_iq4_xs_f16_f16acc_cm2";

const uint64_t matmul_mxfp4_f16_cm2_len = 19240;
const unsigned char matmul_mxfp4_f16_cm2_data[] = "matmul_mxfp4_f16_cm2";

const uint64_t matmul_mxfp4_f16_f16acc_cm2_len = 20520;
const unsigned char matmul_mxfp4_f16_f16acc_cm2_data[] = "matmul_mxfp4_f16_f16acc_cm2";

const uint64_t matmul_mxfp4_f16_ocp_cm2_len = 17608;
const unsigned char matmul_mxfp4_f16_ocp_cm2_data[] = "matmul_mxfp4_f16_ocp_cm2";

const uint64_t matmul_mxfp4_f16_ocp_f16acc_cm2_len = 18904;
const unsigned char matmul_mxfp4_f16_ocp_f16acc_cm2_data[] = "matmul_mxfp4_f16_ocp_f16acc_cm2";

const uint64_t matmul_nvfp4_f16_cm2_len = 20340;
const unsigned char matmul_nvfp4_f16_cm2_data[] = "matmul_nvfp4_f16_cm2";

const uint64_t matmul_nvfp4_f16_f16acc_cm2_len = 21652;
const unsigned char matmul_nvfp4_f16_f16acc_cm2_data[] = "matmul_nvfp4_f16_f16acc_cm2";

const uint64_t matmul_nvfp4_f16_ocp_cm2_len = 18104;
const unsigned char matmul_nvfp4_f16_ocp_cm2_data[] = "matmul_nvfp4_f16_ocp_cm2";

const uint64_t matmul_nvfp4_f16_ocp_f16acc_cm2_len = 19384;
const unsigned char matmul_nvfp4_f16_ocp_f16acc_cm2_data[] = "matmul_nvfp4_f16_ocp_f16acc_cm2";

const uint64_t matmul_q4_k_f16_cm2_len = 35844;
const unsigned char matmul_q4_k_f16_cm2_data[] = "matmul_q4_k_f16_cm2";

const uint64_t matmul_q4_k_f16_f16acc_cm2_len = 37140;
const unsigned char matmul_q4_k_f16_f16acc_cm2_data[] = "matmul_q4_k_f16_f16acc_cm2";

const uint64_t matmul_q5_k_f16_cm2_len = 36544;
const unsigned char matmul_q5_k_f16_cm2_data[] = "matmul_q5_k_f16_cm2";

const uint64_t matmul_q5_k_f16_f16acc_cm2_len = 37840;
const unsigned char matmul_q5_k_f16_f16acc_cm2_data[] = "matmul_q5_k_f16_f16acc_cm2";

const uint64_t matmul_quant_f16_cm2_len = 52992;
const unsigned char matmul_quant_f16_cm2_data[] = "matmul_quant_f16_cm2";

const uint64_t matmul_quant_f16_f16acc_cm2_len = 54256;
const unsigned char matmul_quant_f16_f16acc_cm2_data[] = "matmul_quant_f16_f16acc_cm2";


const uint64_t matmul_id_iq3_s_q8_1_len = 27652;
const unsigned char matmul_id_iq3_s_q8_1_data[] = "matmul_id_iq3_s_q8_1";

const uint64_t matmul_id_iq3_s_q8_1_fp32_len = 27596;
const unsigned char matmul_id_iq3_s_q8_1_fp32_data[] = "matmul_id_iq3_s_q8_1_fp32";

const uint64_t matmul_id_iq4_xs_q8_1_len = 17232;
const unsigned char matmul_id_iq4_xs_q8_1_data[] = "matmul_id_iq4_xs_q8_1";

const uint64_t matmul_id_iq4_xs_q8_1_fp32_len = 17176;
const unsigned char matmul_id_iq4_xs_q8_1_fp32_data[] = "matmul_id_iq4_xs_q8_1_fp32";

const uint64_t matmul_id_mxfp4_q8_1_len = 16828;
const unsigned char matmul_id_mxfp4_q8_1_data[] = "matmul_id_mxfp4_q8_1";

const uint64_t matmul_id_mxfp4_q8_1_fp32_len = 16772;
const unsigned char matmul_id_mxfp4_q8_1_fp32_data[] = "matmul_id_mxfp4_q8_1_fp32";

const uint64_t matmul_id_q2_0_q8_1_len = 15200;
const unsigned char matmul_id_q2_0_q8_1_data[] = "matmul_id_q2_0_q8_1";

const uint64_t matmul_id_q2_0_q8_1_fp32_len = 15160;
const unsigned char matmul_id_q2_0_q8_1_fp32_data[] = "matmul_id_q2_0_q8_1_fp32";

const uint64_t matmul_id_q2_k_q8_1_len = 17704;
const unsigned char matmul_id_q2_k_q8_1_data[] = "matmul_id_q2_k_q8_1";

const uint64_t matmul_id_q2_k_q8_1_fp32_len = 17664;
const unsigned char matmul_id_q2_k_q8_1_fp32_data[] = "matmul_id_q2_k_q8_1_fp32";

const uint64_t matmul_id_q3_k_q8_1_len = 18368;
const unsigned char matmul_id_q3_k_q8_1_data[] = "matmul_id_q3_k_q8_1";

const uint64_t matmul_id_q3_k_q8_1_fp32_len = 18280;
const unsigned char matmul_id_q3_k_q8_1_fp32_data[] = "matmul_id_q3_k_q8_1_fp32";

const uint64_t matmul_id_q4_0_q8_1_len = 14820;
const unsigned char matmul_id_q4_0_q8_1_data[] = "matmul_id_q4_0_q8_1";

const uint64_t matmul_id_q4_0_q8_1_fp32_len = 14780;
const unsigned char matmul_id_q4_0_q8_1_fp32_data[] = "matmul_id_q4_0_q8_1_fp32";

const uint64_t matmul_id_q4_1_q8_1_len = 14728;
const unsigned char matmul_id_q4_1_q8_1_data[] = "matmul_id_q4_1_q8_1";

const uint64_t matmul_id_q4_1_q8_1_fp32_len = 14672;
const unsigned char matmul_id_q4_1_q8_1_fp32_data[] = "matmul_id_q4_1_q8_1_fp32";

const uint64_t matmul_id_q4_k_q8_1_len = 16820;
const unsigned char matmul_id_q4_k_q8_1_data[] = "matmul_id_q4_k_q8_1";

const uint64_t matmul_id_q4_k_q8_1_fp32_len = 16716;
const unsigned char matmul_id_q4_k_q8_1_fp32_data[] = "matmul_id_q4_k_q8_1_fp32";

const uint64_t matmul_id_q5_0_q8_1_len = 16120;
const unsigned char matmul_id_q5_0_q8_1_data[] = "matmul_id_q5_0_q8_1";

const uint64_t matmul_id_q5_0_q8_1_fp32_len = 16080;
const unsigned char matmul_id_q5_0_q8_1_fp32_data[] = "matmul_id_q5_0_q8_1_fp32";

const uint64_t matmul_id_q5_1_q8_1_len = 15908;
const unsigned char matmul_id_q5_1_q8_1_data[] = "matmul_id_q5_1_q8_1";

const uint64_t matmul_id_q5_1_q8_1_fp32_len = 15852;
const unsigned char matmul_id_q5_1_q8_1_fp32_data[] = "matmul_id_q5_1_q8_1_fp32";

const uint64_t matmul_id_q5_k_q8_1_len = 16972;
const unsigned char matmul_id_q5_k_q8_1_data[] = "matmul_id_q5_k_q8_1";

const uint64_t matmul_id_q5_k_q8_1_fp32_len = 16868;
const unsigned char matmul_id_q5_k_q8_1_fp32_data[] = "matmul_id_q5_k_q8_1_fp32";

const uint64_t matmul_id_q6_k_q8_1_len = 16484;
const unsigned char matmul_id_q6_k_q8_1_data[] = "matmul_id_q6_k_q8_1";

const uint64_t matmul_id_q6_k_q8_1_fp32_len = 16396;
const unsigned char matmul_id_q6_k_q8_1_fp32_data[] = "matmul_id_q6_k_q8_1_fp32";

const uint64_t matmul_id_q8_0_q8_1_len = 14856;
const unsigned char matmul_id_q8_0_q8_1_data[] = "matmul_id_q8_0_q8_1";

const uint64_t matmul_id_q8_0_q8_1_fp32_len = 14832;
const unsigned char matmul_id_q8_0_q8_1_fp32_data[] = "matmul_id_q8_0_q8_1_fp32";

const uint64_t matmul_id_subgroup_iq3_s_q8_1_len = 42844;
const unsigned char matmul_id_subgroup_iq3_s_q8_1_data[] = "matmul_id_subgroup_iq3_s_q8_1";

const uint64_t matmul_id_subgroup_iq3_s_q8_1_fp32_len = 42788;
const unsigned char matmul_id_subgroup_iq3_s_q8_1_fp32_data[] = "matmul_id_subgroup_iq3_s_q8_1_fp32";

const uint64_t matmul_id_subgroup_iq4_xs_q8_1_len = 32392;
const unsigned char matmul_id_subgroup_iq4_xs_q8_1_data[] = "matmul_id_subgroup_iq4_xs_q8_1";

const uint64_t matmul_id_subgroup_iq4_xs_q8_1_fp32_len = 32336;
const unsigned char matmul_id_subgroup_iq4_xs_q8_1_fp32_data[] = "matmul_id_subgroup_iq4_xs_q8_1_fp32";

const uint64_t matmul_id_subgroup_mxfp4_q8_1_len = 32004;
const unsigned char matmul_id_subgroup_mxfp4_q8_1_data[] = "matmul_id_subgroup_mxfp4_q8_1";

const uint64_t matmul_id_subgroup_mxfp4_q8_1_fp32_len = 31948;
const unsigned char matmul_id_subgroup_mxfp4_q8_1_fp32_data[] = "matmul_id_subgroup_mxfp4_q8_1_fp32";

const uint64_t matmul_id_subgroup_q2_0_q8_1_len = 30440;
const unsigned char matmul_id_subgroup_q2_0_q8_1_data[] = "matmul_id_subgroup_q2_0_q8_1";

const uint64_t matmul_id_subgroup_q2_0_q8_1_fp32_len = 30400;
const unsigned char matmul_id_subgroup_q2_0_q8_1_fp32_data[] = "matmul_id_subgroup_q2_0_q8_1_fp32";

const uint64_t matmul_id_subgroup_q2_k_q8_1_len = 32928;
const unsigned char matmul_id_subgroup_q2_k_q8_1_data[] = "matmul_id_subgroup_q2_k_q8_1";

const uint64_t matmul_id_subgroup_q2_k_q8_1_fp32_len = 32888;
const unsigned char matmul_id_subgroup_q2_k_q8_1_fp32_data[] = "matmul_id_subgroup_q2_k_q8_1_fp32";

const uint64_t matmul_id_subgroup_q3_k_q8_1_len = 33592;
const unsigned char matmul_id_subgroup_q3_k_q8_1_data[] = "matmul_id_subgroup_q3_k_q8_1";

const uint64_t matmul_id_subgroup_q3_k_q8_1_fp32_len = 33504;
const unsigned char matmul_id_subgroup_q3_k_q8_1_fp32_data[] = "matmul_id_subgroup_q3_k_q8_1_fp32";

const uint64_t matmul_id_subgroup_q4_0_q8_1_len = 30044;
const unsigned char matmul_id_subgroup_q4_0_q8_1_data[] = "matmul_id_subgroup_q4_0_q8_1";

const uint64_t matmul_id_subgroup_q4_0_q8_1_fp32_len = 30004;
const unsigned char matmul_id_subgroup_q4_0_q8_1_fp32_data[] = "matmul_id_subgroup_q4_0_q8_1_fp32";

const uint64_t matmul_id_subgroup_q4_1_q8_1_len = 29952;
const unsigned char matmul_id_subgroup_q4_1_q8_1_data[] = "matmul_id_subgroup_q4_1_q8_1";

const uint64_t matmul_id_subgroup_q4_1_q8_1_fp32_len = 29896;
const unsigned char matmul_id_subgroup_q4_1_q8_1_fp32_data[] = "matmul_id_subgroup_q4_1_q8_1_fp32";

const uint64_t matmul_id_subgroup_q4_k_q8_1_len = 32028;
const unsigned char matmul_id_subgroup_q4_k_q8_1_data[] = "matmul_id_subgroup_q4_k_q8_1";

const uint64_t matmul_id_subgroup_q4_k_q8_1_fp32_len = 31924;
const unsigned char matmul_id_subgroup_q4_k_q8_1_fp32_data[] = "matmul_id_subgroup_q4_k_q8_1_fp32";

const uint64_t matmul_id_subgroup_q5_0_q8_1_len = 31328;
const unsigned char matmul_id_subgroup_q5_0_q8_1_data[] = "matmul_id_subgroup_q5_0_q8_1";

const uint64_t matmul_id_subgroup_q5_0_q8_1_fp32_len = 31288;
const unsigned char matmul_id_subgroup_q5_0_q8_1_fp32_data[] = "matmul_id_subgroup_q5_0_q8_1_fp32";

const uint64_t matmul_id_subgroup_q5_1_q8_1_len = 31116;
const unsigned char matmul_id_subgroup_q5_1_q8_1_data[] = "matmul_id_subgroup_q5_1_q8_1";

const uint64_t matmul_id_subgroup_q5_1_q8_1_fp32_len = 31060;
const unsigned char matmul_id_subgroup_q5_1_q8_1_fp32_data[] = "matmul_id_subgroup_q5_1_q8_1_fp32";

const uint64_t matmul_id_subgroup_q5_k_q8_1_len = 32196;
const unsigned char matmul_id_subgroup_q5_k_q8_1_data[] = "matmul_id_subgroup_q5_k_q8_1";

const uint64_t matmul_id_subgroup_q5_k_q8_1_fp32_len = 32092;
const unsigned char matmul_id_subgroup_q5_k_q8_1_fp32_data[] = "matmul_id_subgroup_q5_k_q8_1_fp32";

const uint64_t matmul_id_subgroup_q6_k_q8_1_len = 31724;
const unsigned char matmul_id_subgroup_q6_k_q8_1_data[] = "matmul_id_subgroup_q6_k_q8_1";

const uint64_t matmul_id_subgroup_q6_k_q8_1_fp32_len = 31636;
const unsigned char matmul_id_subgroup_q6_k_q8_1_fp32_data[] = "matmul_id_subgroup_q6_k_q8_1_fp32";

const uint64_t matmul_id_subgroup_q8_0_q8_1_len = 30096;
const unsigned char matmul_id_subgroup_q8_0_q8_1_data[] = "matmul_id_subgroup_q8_0_q8_1";

const uint64_t matmul_id_subgroup_q8_0_q8_1_fp32_len = 30072;
const unsigned char matmul_id_subgroup_q8_0_q8_1_fp32_data[] = "matmul_id_subgroup_q8_0_q8_1_fp32";

const uint64_t matmul_iq3_s_q8_1_len = 34900;
const unsigned char matmul_iq3_s_q8_1_data[] = "matmul_iq3_s_q8_1";

const uint64_t matmul_iq3_s_q8_1_fp32_len = 34844;
const unsigned char matmul_iq3_s_q8_1_fp32_data[] = "matmul_iq3_s_q8_1_fp32";

const uint64_t matmul_iq4_xs_q8_1_len = 23264;
const unsigned char matmul_iq4_xs_q8_1_data[] = "matmul_iq4_xs_q8_1";

const uint64_t matmul_iq4_xs_q8_1_fp32_len = 23208;
const unsigned char matmul_iq4_xs_q8_1_fp32_data[] = "matmul_iq4_xs_q8_1_fp32";

const uint64_t matmul_mxfp4_q8_1_len = 22936;
const unsigned char matmul_mxfp4_q8_1_data[] = "matmul_mxfp4_q8_1";

const uint64_t matmul_mxfp4_q8_1_fp32_len = 22880;
const unsigned char matmul_mxfp4_q8_1_fp32_data[] = "matmul_mxfp4_q8_1_fp32";

const uint64_t matmul_q2_0_q8_1_len = 18508;
const unsigned char matmul_q2_0_q8_1_data[] = "matmul_q2_0_q8_1";

const uint64_t matmul_q2_0_q8_1_fp32_len = 18564;
const unsigned char matmul_q2_0_q8_1_fp32_data[] = "matmul_q2_0_q8_1_fp32";

const uint64_t matmul_q2_k_q8_1_len = 22512;
const unsigned char matmul_q2_k_q8_1_data[] = "matmul_q2_k_q8_1";

const uint64_t matmul_q2_k_q8_1_fp32_len = 22568;
const unsigned char matmul_q2_k_q8_1_fp32_data[] = "matmul_q2_k_q8_1_fp32";

const uint64_t matmul_q3_k_q8_1_len = 29248;
const unsigned char matmul_q3_k_q8_1_data[] = "matmul_q3_k_q8_1";

const uint64_t matmul_q3_k_q8_1_fp32_len = 29160;
const unsigned char matmul_q3_k_q8_1_fp32_data[] = "matmul_q3_k_q8_1_fp32";

const uint64_t matmul_q4_0_q8_1_len = 17376;
const unsigned char matmul_q4_0_q8_1_data[] = "matmul_q4_0_q8_1";

const uint64_t matmul_q4_0_q8_1_fp32_len = 17432;
const unsigned char matmul_q4_0_q8_1_fp32_data[] = "matmul_q4_0_q8_1_fp32";

const uint64_t matmul_q4_1_q8_1_len = 16872;
const unsigned char matmul_q4_1_q8_1_data[] = "matmul_q4_1_q8_1";

const uint64_t matmul_q4_1_q8_1_fp32_len = 16912;
const unsigned char matmul_q4_1_q8_1_fp32_data[] = "matmul_q4_1_q8_1_fp32";

const uint64_t matmul_q4_k_q8_1_len = 23408;
const unsigned char matmul_q4_k_q8_1_data[] = "matmul_q4_k_q8_1";

const uint64_t matmul_q4_k_q8_1_fp32_len = 23304;
const unsigned char matmul_q4_k_q8_1_fp32_data[] = "matmul_q4_k_q8_1_fp32";

const uint64_t matmul_q5_0_q8_1_len = 19180;
const unsigned char matmul_q5_0_q8_1_data[] = "matmul_q5_0_q8_1";

const uint64_t matmul_q5_0_q8_1_fp32_len = 19236;
const unsigned char matmul_q5_0_q8_1_fp32_data[] = "matmul_q5_0_q8_1_fp32";

const uint64_t matmul_q5_1_q8_1_len = 18292;
const unsigned char matmul_q5_1_q8_1_data[] = "matmul_q5_1_q8_1";

const uint64_t matmul_q5_1_q8_1_fp32_len = 18332;
const unsigned char matmul_q5_1_q8_1_fp32_data[] = "matmul_q5_1_q8_1_fp32";

const uint64_t matmul_q5_k_q8_1_len = 23488;
const unsigned char matmul_q5_k_q8_1_data[] = "matmul_q5_k_q8_1";

const uint64_t matmul_q5_k_q8_1_fp32_len = 23384;
const unsigned char matmul_q5_k_q8_1_fp32_data[] = "matmul_q5_k_q8_1_fp32";

const uint64_t matmul_q6_k_q8_1_len = 22788;
const unsigned char matmul_q6_k_q8_1_data[] = "matmul_q6_k_q8_1";

const uint64_t matmul_q6_k_q8_1_fp32_len = 22700;
const unsigned char matmul_q6_k_q8_1_fp32_data[] = "matmul_q6_k_q8_1_fp32";

const uint64_t matmul_q8_0_q8_1_len = 17380;
const unsigned char matmul_q8_0_q8_1_data[] = "matmul_q8_0_q8_1";

const uint64_t matmul_q8_0_q8_1_fp32_len = 17452;
const unsigned char matmul_q8_0_q8_1_fp32_data[] = "matmul_q8_0_q8_1_fp32";


const uint64_t matmul_id_subgroup_iq4_nl_q8_1_cm1_len = 41452;
const unsigned char matmul_id_subgroup_iq4_nl_q8_1_cm1_data[] = "matmul_id_subgroup_iq4_nl_q8_1_cm1";

const uint64_t matmul_id_subgroup_iq4_xs_q8_1_cm1_len = 42936;
const unsigned char matmul_id_subgroup_iq4_xs_q8_1_cm1_data[] = "matmul_id_subgroup_iq4_xs_q8_1_cm1";

const uint64_t matmul_id_subgroup_mxfp4_q8_1_cm1_len = 41796;
const unsigned char matmul_id_subgroup_mxfp4_q8_1_cm1_data[] = "matmul_id_subgroup_mxfp4_q8_1_cm1";

const uint64_t matmul_id_subgroup_nvfp4_q8_1_cm1_len = 43420;
const unsigned char matmul_id_subgroup_nvfp4_q8_1_cm1_data[] = "matmul_id_subgroup_nvfp4_q8_1_cm1";

const uint64_t matmul_id_subgroup_q3_k_q8_1_cm1_len = 42148;
const unsigned char matmul_id_subgroup_q3_k_q8_1_cm1_data[] = "matmul_id_subgroup_q3_k_q8_1_cm1";

const uint64_t matmul_id_subgroup_q4_0_q8_1_cm1_len = 39900;
const unsigned char matmul_id_subgroup_q4_0_q8_1_cm1_data[] = "matmul_id_subgroup_q4_0_q8_1_cm1";

const uint64_t matmul_id_subgroup_q4_1_q8_1_cm1_len = 41252;
const unsigned char matmul_id_subgroup_q4_1_q8_1_cm1_data[] = "matmul_id_subgroup_q4_1_q8_1_cm1";

const uint64_t matmul_id_subgroup_q4_k_q8_1_cm1_len = 43960;
const unsigned char matmul_id_subgroup_q4_k_q8_1_cm1_data[] = "matmul_id_subgroup_q4_k_q8_1_cm1";

const uint64_t matmul_id_subgroup_q5_0_q8_1_cm1_len = 40700;
const unsigned char matmul_id_subgroup_q5_0_q8_1_cm1_data[] = "matmul_id_subgroup_q5_0_q8_1_cm1";

const uint64_t matmul_id_subgroup_q5_1_q8_1_cm1_len = 41936;
const unsigned char matmul_id_subgroup_q5_1_q8_1_cm1_data[] = "matmul_id_subgroup_q5_1_q8_1_cm1";

const uint64_t matmul_id_subgroup_q5_k_q8_1_cm1_len = 44896;
const unsigned char matmul_id_subgroup_q5_k_q8_1_cm1_data[] = "matmul_id_subgroup_q5_k_q8_1_cm1";

const uint64_t matmul_id_subgroup_q6_k_q8_1_cm1_len = 41528;
const unsigned char matmul_id_subgroup_q6_k_q8_1_cm1_data[] = "matmul_id_subgroup_q6_k_q8_1_cm1";

const uint64_t matmul_id_subgroup_q8_0_q8_1_cm1_len = 39312;
const unsigned char matmul_id_subgroup_q8_0_q8_1_cm1_data[] = "matmul_id_subgroup_q8_0_q8_1_cm1";

const uint64_t matmul_iq4_nl_q8_1_cm1_len = 34548;
const unsigned char matmul_iq4_nl_q8_1_cm1_data[] = "matmul_iq4_nl_q8_1_cm1";

const uint64_t matmul_iq4_xs_q8_1_cm1_len = 36052;
const unsigned char matmul_iq4_xs_q8_1_cm1_data[] = "matmul_iq4_xs_q8_1_cm1";

const uint64_t matmul_mxfp4_q8_1_cm1_len = 34852;
const unsigned char matmul_mxfp4_q8_1_cm1_data[] = "matmul_mxfp4_q8_1_cm1";

const uint64_t matmul_nvfp4_q8_1_cm1_len = 36492;
const unsigned char matmul_nvfp4_q8_1_cm1_data[] = "matmul_nvfp4_q8_1_cm1";

const uint64_t matmul_q3_k_q8_1_cm1_len = 35192;
const unsigned char matmul_q3_k_q8_1_cm1_data[] = "matmul_q3_k_q8_1_cm1";

const uint64_t matmul_q4_0_q8_1_cm1_len = 32928;
const unsigned char matmul_q4_0_q8_1_cm1_data[] = "matmul_q4_0_q8_1_cm1";

const uint64_t matmul_q4_1_q8_1_cm1_len = 34256;
const unsigned char matmul_q4_1_q8_1_cm1_data[] = "matmul_q4_1_q8_1_cm1";

const uint64_t matmul_q4_k_q8_1_cm1_len = 36980;
const unsigned char matmul_q4_k_q8_1_cm1_data[] = "matmul_q4_k_q8_1_cm1";

const uint64_t matmul_q5_0_q8_1_cm1_len = 33744;
const unsigned char matmul_q5_0_q8_1_cm1_data[] = "matmul_q5_0_q8_1_cm1";

const uint64_t matmul_q5_1_q8_1_cm1_len = 34956;
const unsigned char matmul_q5_1_q8_1_cm1_data[] = "matmul_q5_1_q8_1_cm1";

const uint64_t matmul_q5_k_q8_1_cm1_len = 37916;
const unsigned char matmul_q5_k_q8_1_cm1_data[] = "matmul_q5_k_q8_1_cm1";

const uint64_t matmul_q6_k_q8_1_cm1_len = 34556;
const unsigned char matmul_q6_k_q8_1_cm1_data[] = "matmul_q6_k_q8_1_cm1";

const uint64_t matmul_q8_0_q8_1_cm1_len = 32340;
const unsigned char matmul_q8_0_q8_1_cm1_data[] = "matmul_q8_0_q8_1_cm1";


const uint64_t multi_add_f32_len = 7996;
const unsigned char multi_add_f32_data[] = "multi_add_f32";

const uint64_t multi_add_rms_f32_len = 11772;
const unsigned char multi_add_rms_f32_data[] = "multi_add_rms_f32";


const uint64_t norm_f32_len = 6144;
const unsigned char norm_f32_data[] = "norm_f32";


const uint64_t opt_step_adamw_f32_len = 2760;
const unsigned char opt_step_adamw_f32_data[] = "opt_step_adamw_f32";


const uint64_t opt_step_sgd_f32_len = 1796;
const unsigned char opt_step_sgd_f32_data[] = "opt_step_sgd_f32";


const uint64_t out_prod_f32_len = 4420;
const unsigned char out_prod_f32_data[] = "out_prod_f32";


const uint64_t pad_f32_len = 5864;
const unsigned char pad_f32_data[] = "pad_f32";


const uint64_t pad_reflect_1d_f32_len = 4300;
const unsigned char pad_reflect_1d_f32_data[] = "pad_reflect_1d_f32";


const uint64_t pool1d_f32_len = 2796;
const unsigned char pool1d_f32_data[] = "pool1d_f32";


const uint64_t pool2d_f32_len = 3504;
const unsigned char pool2d_f32_data[] = "pool2d_f32";


const uint64_t quantize_q8_1_len = 3768;
const unsigned char quantize_q8_1_data[] = "quantize_q8_1";

const uint64_t quantize_q8_1_subgroup_len = 2892;
const unsigned char quantize_q8_1_subgroup_data[] = "quantize_q8_1_subgroup";

const uint64_t quantize_q8_1_x4_len = 4092;
const unsigned char quantize_q8_1_x4_data[] = "quantize_q8_1_x4";

const uint64_t quantize_q8_1_x4_subgroup_len = 3216;
const unsigned char quantize_q8_1_x4_subgroup_data[] = "quantize_q8_1_x4_subgroup";


const uint64_t reglu_f16_len = 5284;
const unsigned char reglu_f16_data[] = "reglu_f16";

const uint64_t reglu_f32_len = 5120;
const unsigned char reglu_f32_data[] = "reglu_f32";


const uint64_t repeat_i16_len = 4404;
const unsigned char repeat_i16_data[] = "repeat_i16";

const uint64_t repeat_i32_len = 4380;
const unsigned char repeat_i32_data[] = "repeat_i32";


const uint64_t repeat_back_f32_len = 4768;
const unsigned char repeat_back_f32_data[] = "repeat_back_f32";


const uint64_t rms_norm_f32_len = 67852;
const unsigned char rms_norm_f32_data[] = "rms_norm_f32";

const uint64_t rms_norm_mul_add_f32_len = 72216;
const unsigned char rms_norm_mul_add_f32_data[] = "rms_norm_mul_add_f32";

const uint64_t rms_norm_mul_rope_f32_f16_len = 27768;
const unsigned char rms_norm_mul_rope_f32_f16_data[] = "rms_norm_mul_rope_f32_f16";

const uint64_t rms_norm_mul_rope_f32_f32_len = 27604;
const unsigned char rms_norm_mul_rope_f32_f32_data[] = "rms_norm_mul_rope_f32_f32";

const uint64_t rms_norm_set_rows_f32_f16_len = 68228;
const unsigned char rms_norm_set_rows_f32_f16_data[] = "rms_norm_set_rows_f32_f16";

const uint64_t rms_norm_set_rows_f32_f32_len = 67712;
const unsigned char rms_norm_set_rows_f32_f32_data[] = "rms_norm_set_rows_f32_f32";


const uint64_t rms_norm_back_f32_len = 3232;
const unsigned char rms_norm_back_f32_data[] = "rms_norm_back_f32";


const uint64_t rms_norm_mul_add_partials_f32_len = 6256;
const unsigned char rms_norm_mul_add_partials_f32_data[] = "rms_norm_mul_add_partials_f32";

const uint64_t rms_norm_partials_f32_len = 5492;
const unsigned char rms_norm_partials_f32_data[] = "rms_norm_partials_f32";


const uint64_t roll_f32_len = 5644;
const unsigned char roll_f32_data[] = "roll_f32";


const uint64_t rope_multi_f16_len = 17420;
const unsigned char rope_multi_f16_data[] = "rope_multi_f16";

const uint64_t rope_multi_f32_len = 17320;
const unsigned char rope_multi_f32_data[] = "rope_multi_f32";

const uint64_t rope_multi_f32_f16_len = 17420;
const unsigned char rope_multi_f32_f16_data[] = "rope_multi_f32_f16";


const uint64_t rope_neox_f16_len = 12852;
const unsigned char rope_neox_f16_data[] = "rope_neox_f16";

const uint64_t rope_neox_f32_len = 12752;
const unsigned char rope_neox_f32_data[] = "rope_neox_f32";

const uint64_t rope_neox_f32_f16_len = 12852;
const unsigned char rope_neox_f32_f16_data[] = "rope_neox_f32_f16";


const uint64_t rope_norm_f16_len = 12216;
const unsigned char rope_norm_f16_data[] = "rope_norm_f16";

const uint64_t rope_norm_f32_len = 12116;
const unsigned char rope_norm_f32_data[] = "rope_norm_f32";

const uint64_t rope_norm_f32_f16_len = 12216;
const unsigned char rope_norm_f32_f16_data[] = "rope_norm_f32_f16";


const uint64_t rope_vision_f16_len = 12472;
const unsigned char rope_vision_f16_data[] = "rope_vision_f16";

const uint64_t rope_vision_f32_len = 12372;
const unsigned char rope_vision_f32_data[] = "rope_vision_f32";


const uint64_t scale_f32_len = 2556;
const unsigned char scale_f32_data[] = "scale_f32";


const uint64_t silu_back_f32_len = 1828;
const unsigned char silu_back_f32_data[] = "silu_back_f32";


const uint64_t snake_bf16_len = 4104;
const unsigned char snake_bf16_data[] = "snake_bf16";

const uint64_t snake_f16_len = 1976;
const unsigned char snake_f16_data[] = "snake_f16";

const uint64_t snake_f32_len = 1908;
const unsigned char snake_f32_data[] = "snake_f32";


const uint64_t soft_max_f32_len = 78704;
const unsigned char soft_max_f32_data[] = "soft_max_f32";

const uint64_t soft_max_f32_f16_len = 79940;
const unsigned char soft_max_f32_f16_data[] = "soft_max_f32_f16";


const uint64_t soft_max_back_f32_len = 2984;
const unsigned char soft_max_back_f32_data[] = "soft_max_back_f32";


const uint64_t soft_max_large1_f32_len = 5368;
const unsigned char soft_max_large1_f32_data[] = "soft_max_large1_f32";

const uint64_t soft_max_large1_f32_f16_len = 5420;
const unsigned char soft_max_large1_f32_f16_data[] = "soft_max_large1_f32_f16";


const uint64_t soft_max_large2_f32_len = 6452;
const unsigned char soft_max_large2_f32_data[] = "soft_max_large2_f32";

const uint64_t soft_max_large2_f32_f16_len = 6504;
const unsigned char soft_max_large2_f32_f16_data[] = "soft_max_large2_f32_f16";


const uint64_t soft_max_large3_f32_len = 4428;
const unsigned char soft_max_large3_f32_data[] = "soft_max_large3_f32";

const uint64_t soft_max_large3_f32_f16_len = 4436;
const unsigned char soft_max_large3_f32_f16_data[] = "soft_max_large3_f32_f16";


const uint64_t solve_tri_f32_len = 6136;
const unsigned char solve_tri_f32_data[] = "solve_tri_f32";


const uint64_t ssm_conv_f32_len = 4268;
const unsigned char ssm_conv_f32_data[] = "ssm_conv_f32";


const uint64_t ssm_scan_f32_len = 7696;
const unsigned char ssm_scan_f32_data[] = "ssm_scan_f32";

const uint64_t ssm_scan_subgroup_f32_len = 7132;
const unsigned char ssm_scan_subgroup_f32_data[] = "ssm_scan_subgroup_f32";


const uint64_t sub_f16_f16_f16_len = 5984;
const unsigned char sub_f16_f16_f16_data[] = "sub_f16_f16_f16";

const uint64_t sub_f16_f16_f32_len = 5984;
const unsigned char sub_f16_f16_f32_data[] = "sub_f16_f16_f32";

const uint64_t sub_f16_f32_f16_len = 5984;
const unsigned char sub_f16_f32_f16_data[] = "sub_f16_f32_f16";

const uint64_t sub_f16_f32_f32_len = 5968;
const unsigned char sub_f16_f32_f32_data[] = "sub_f16_f32_f32";

const uint64_t sub_f32_len = 5916;
const unsigned char sub_f32_data[] = "sub_f32";

const uint64_t sub_f32_f16_f16_len = 5984;
const unsigned char sub_f32_f16_f16_data[] = "sub_f32_f16_f16";

const uint64_t sub_f32_f16_f32_len = 5968;
const unsigned char sub_f32_f16_f32_data[] = "sub_f32_f16_f32";

const uint64_t sub_f32_f32_f16_len = 5968;
const unsigned char sub_f32_f32_f16_data[] = "sub_f32_f32_f16";

const uint64_t sub_f32_f32_f32_len = 5916;
const unsigned char sub_f32_f32_f32_data[] = "sub_f32_f32_f32";

const void * sub_data[2][2][2] = {{{sub_f32_f32_f32_data,sub_f32_f32_f16_data,}, {sub_f32_f16_f32_data,sub_f32_f16_f16_data,}, }, {{sub_f16_f32_f32_data,sub_f16_f32_f16_data,}, {sub_f16_f16_f32_data,sub_f16_f16_f16_data,}, }, };
const uint64_t sub_len[2][2][2] = {{{sub_f32_f32_f32_len,sub_f32_f32_f16_len,}, {sub_f32_f16_f32_len,sub_f32_f16_f16_len,}, }, {{sub_f16_f32_f32_len,sub_f16_f32_f16_len,}, {sub_f16_f16_f32_len,sub_f16_f16_f16_len,}, }, };

const uint64_t sum_rows_f32_len = 3884;
const unsigned char sum_rows_f32_data[] = "sum_rows_f32";


const uint64_t swiglu_f16_len = 5440;
const unsigned char swiglu_f16_data[] = "swiglu_f16";

const uint64_t swiglu_f32_len = 5276;
const unsigned char swiglu_f32_data[] = "swiglu_f32";


const uint64_t swiglu_clamp_f16_len = 5808;
const unsigned char swiglu_clamp_f16_data[] = "swiglu_clamp_f16";

const uint64_t swiglu_clamp_f32_len = 5644;
const unsigned char swiglu_clamp_f32_data[] = "swiglu_clamp_f32";


const uint64_t swiglu_oai_f16_len = 6124;
const unsigned char swiglu_oai_f16_data[] = "swiglu_oai_f16";

const uint64_t swiglu_oai_f32_len = 5960;
const unsigned char swiglu_oai_f32_data[] = "swiglu_oai_f32";


const uint64_t timestep_embedding_f32_len = 1920;
const unsigned char timestep_embedding_f32_data[] = "timestep_embedding_f32";


const uint64_t topk_argsort_f32_len = 9232;
const unsigned char topk_argsort_f32_data[] = "topk_argsort_f32";


const uint64_t topk_moe_f32_len = 11624;
const unsigned char topk_moe_f32_data[] = "topk_moe_f32";


const uint64_t topk_nary_search_f32_len = 9624;
const unsigned char topk_nary_search_f32_data[] = "topk_nary_search_f32";


const uint64_t topk_radix_select_f32_len = 6952;
const unsigned char topk_radix_select_f32_data[] = "topk_radix_select_f32";


const uint64_t tri_f16_len = 6352;
const unsigned char tri_f16_data[] = "tri_f16";

const uint64_t tri_f32_len = 6284;
const unsigned char tri_f32_data[] = "tri_f32";


const uint64_t abs_f16_len = 4752;
const unsigned char abs_f16_data[] = "abs_f16";

const uint64_t abs_f32_len = 4700;
const unsigned char abs_f32_data[] = "abs_f32";

const uint64_t ceil_f16_len = 4752;
const unsigned char ceil_f16_data[] = "ceil_f16";

const uint64_t ceil_f32_len = 4700;
const unsigned char ceil_f32_data[] = "ceil_f32";

const uint64_t clamp_f16_len = 4880;
const unsigned char clamp_f16_data[] = "clamp_f16";

const uint64_t clamp_f32_len = 4828;
const unsigned char clamp_f32_data[] = "clamp_f32";

const uint64_t cos_f16_len = 4752;
const unsigned char cos_f16_data[] = "cos_f16";

const uint64_t cos_f32_len = 4700;
const unsigned char cos_f32_data[] = "cos_f32";

const uint64_t elu_f16_len = 4920;
const unsigned char elu_f16_data[] = "elu_f16";

const uint64_t elu_f32_len = 4868;
const unsigned char elu_f32_data[] = "elu_f32";

const uint64_t exp_f16_len = 4752;
const unsigned char exp_f16_data[] = "exp_f16";

const uint64_t exp_f32_len = 4700;
const unsigned char exp_f32_data[] = "exp_f32";

const uint64_t expm1_f16_len = 5276;
const unsigned char expm1_f16_data[] = "expm1_f16";

const uint64_t expm1_f32_len = 5224;
const unsigned char expm1_f32_data[] = "expm1_f32";

const uint64_t floor_f16_len = 4752;
const unsigned char floor_f16_data[] = "floor_f16";

const uint64_t floor_f32_len = 4700;
const unsigned char floor_f32_data[] = "floor_f32";

const uint64_t gelu_erf_f16_len = 5360;
const unsigned char gelu_erf_f16_data[] = "gelu_erf_f16";

const uint64_t gelu_erf_f32_len = 5308;
const unsigned char gelu_erf_f32_data[] = "gelu_erf_f32";

const uint64_t gelu_f16_len = 5052;
const unsigned char gelu_f16_data[] = "gelu_f16";

const uint64_t gelu_f32_len = 5000;
const unsigned char gelu_f32_data[] = "gelu_f32";

const uint64_t gelu_mul_f16_len = 9340;
const unsigned char gelu_mul_f16_data[] = "gelu_mul_f16";

const uint64_t gelu_mul_f32_len = 9224;
const unsigned char gelu_mul_f32_data[] = "gelu_mul_f32";

const uint64_t gelu_quick_f16_len = 4864;
const unsigned char gelu_quick_f16_data[] = "gelu_quick_f16";

const uint64_t gelu_quick_f32_len = 4812;
const unsigned char gelu_quick_f32_data[] = "gelu_quick_f32";

const uint64_t hardsigmoid_f16_len = 4888;
const unsigned char hardsigmoid_f16_data[] = "hardsigmoid_f16";

const uint64_t hardsigmoid_f32_len = 4836;
const unsigned char hardsigmoid_f32_data[] = "hardsigmoid_f32";

const uint64_t hardswish_f16_len = 4908;
const unsigned char hardswish_f16_data[] = "hardswish_f16";

const uint64_t hardswish_f32_len = 4856;
const unsigned char hardswish_f32_data[] = "hardswish_f32";

const uint64_t leaky_relu_f16_len = 4908;
const unsigned char leaky_relu_f16_data[] = "leaky_relu_f16";

const uint64_t leaky_relu_f32_len = 4856;
const unsigned char leaky_relu_f32_data[] = "leaky_relu_f32";

const uint64_t neg_f16_len = 4744;
const unsigned char neg_f16_data[] = "neg_f16";

const uint64_t neg_f32_len = 4692;
const unsigned char neg_f32_data[] = "neg_f32";

const uint64_t relu_f16_len = 4772;
const unsigned char relu_f16_data[] = "relu_f16";

const uint64_t relu_f32_len = 4720;
const unsigned char relu_f32_data[] = "relu_f32";

const uint64_t round_f16_len = 4964;
const unsigned char round_f16_data[] = "round_f16";

const uint64_t round_f32_len = 4912;
const unsigned char round_f32_data[] = "round_f32";

const uint64_t sgn_f16_len = 4752;
const unsigned char sgn_f16_data[] = "sgn_f16";

const uint64_t sgn_f32_len = 4700;
const unsigned char sgn_f32_data[] = "sgn_f32";

const uint64_t sigmoid_f16_len = 4824;
const unsigned char sigmoid_f16_data[] = "sigmoid_f16";

const uint64_t sigmoid_f32_len = 4772;
const unsigned char sigmoid_f32_data[] = "sigmoid_f32";

const uint64_t sigmoid_mul_f16_len = 8948;
const unsigned char sigmoid_mul_f16_data[] = "sigmoid_mul_f16";

const uint64_t sigmoid_mul_f32_len = 8832;
const unsigned char sigmoid_mul_f32_data[] = "sigmoid_mul_f32";

const uint64_t silu_f16_len = 4824;
const unsigned char silu_f16_data[] = "silu_f16";

const uint64_t silu_f32_len = 4772;
const unsigned char silu_f32_data[] = "silu_f32";

const uint64_t silu_mul_f16_len = 8948;
const unsigned char silu_mul_f16_data[] = "silu_mul_f16";

const uint64_t silu_mul_f32_len = 8832;
const unsigned char silu_mul_f32_data[] = "silu_mul_f32";

const uint64_t sin_f16_len = 4752;
const unsigned char sin_f16_data[] = "sin_f16";

const uint64_t sin_f32_len = 4700;
const unsigned char sin_f32_data[] = "sin_f32";

const uint64_t softplus_f16_len = 4944;
const unsigned char softplus_f16_data[] = "softplus_f16";

const uint64_t softplus_f32_len = 4892;
const unsigned char softplus_f32_data[] = "softplus_f32";

const uint64_t softplus_mul_f16_len = 9172;
const unsigned char softplus_mul_f16_data[] = "softplus_mul_f16";

const uint64_t softplus_mul_f32_len = 9056;
const unsigned char softplus_mul_f32_data[] = "softplus_mul_f32";

const uint64_t sqr_f16_len = 4748;
const unsigned char sqr_f16_data[] = "sqr_f16";

const uint64_t sqr_f32_len = 4696;
const unsigned char sqr_f32_data[] = "sqr_f32";

const uint64_t sqrt_f16_len = 4752;
const unsigned char sqrt_f16_data[] = "sqrt_f16";

const uint64_t sqrt_f32_len = 4700;
const unsigned char sqrt_f32_data[] = "sqrt_f32";

const uint64_t step_f16_len = 4804;
const unsigned char step_f16_data[] = "step_f16";

const uint64_t step_f32_len = 4752;
const unsigned char step_f32_data[] = "step_f32";

const uint64_t tanh_f16_len = 4864;
const unsigned char tanh_f16_data[] = "tanh_f16";

const uint64_t tanh_f32_len = 4812;
const unsigned char tanh_f32_data[] = "tanh_f32";

const uint64_t trunc_f16_len = 4752;
const unsigned char trunc_f16_data[] = "trunc_f16";

const uint64_t trunc_f32_len = 4700;
const unsigned char trunc_f32_data[] = "trunc_f32";

const uint64_t xielu_f16_len = 5832;
const unsigned char xielu_f16_data[] = "xielu_f16";

const uint64_t xielu_f32_len = 5780;
const unsigned char xielu_f32_data[] = "xielu_f32";


const uint64_t upscale_f32_len = 12040;
const unsigned char upscale_f32_data[] = "upscale_f32";


const uint64_t rwkv_wkv6_f32_len = 32112;
const unsigned char rwkv_wkv6_f32_data[] = "rwkv_wkv6_f32";


const uint64_t rwkv_wkv7_f32_len = 32200;
const unsigned char rwkv_wkv7_f32_data[] = "rwkv_wkv7_f32";

