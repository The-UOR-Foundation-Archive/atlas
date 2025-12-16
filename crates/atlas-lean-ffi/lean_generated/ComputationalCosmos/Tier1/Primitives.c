// Lean compiler output
// Module: ComputationalCosmos.Tier1.Primitives
// Imports: Init ComputationalCosmos.Foundation.Basic ComputationalCosmos.Foundation.Triality ComputationalCosmos.DerivedConstants.Level2
#include <lean/lean.h>
#if defined(__clang__)
#pragma clang diagnostic ignored "-Wunused-parameter"
#pragma clang diagnostic ignored "-Wunused-label"
#elif defined(__GNUC__) && !defined(__CLANG__)
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-label"
#pragma GCC diagnostic ignored "-Wunused-but-set-variable"
#endif
#ifdef __cplusplus
extern "C" {
#endif
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Byte_ofNat(lean_object*);
extern lean_object* l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_PhiCoord_ofNat(lean_object*, lean_object*);
uint8_t l_ComputationalCosmos_Foundation_instDecidableEqTrialityIndex(uint8_t, uint8_t);
LEAN_EXPORT lean_object* l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356____boxed(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqCell(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_mirror___boxed(lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqPhiCoord(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_PhiCoord_ofNat___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_crush___boxed(lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqByte(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356_(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Cell_default;
static lean_object* l_ComputationalCosmos_Tier1_Cell_default___closed__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_mirror(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Res96_ofNat(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqPage___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Res96_zero;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqByte___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_PhiCoord_origin;
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_crush(lean_object*);
static lean_object* l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1;
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1;
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
uint8_t lean_nat_dec_lt(lean_object*, lean_object*);
lean_object* lean_nat_mod(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqRes96(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Page_ofNat___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Page_zero;
lean_object* lean_nat_sub(lean_object*, lean_object*);
lean_object* lean_nat_mul(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162_(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Page_ofNat(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Byte_ofNat___boxed(lean_object*);
static uint8_t l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__2;
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqPage(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Byte_zero;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Res96_ofNat___boxed(lean_object*);
static lean_object* l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1;
extern lean_object* l_ComputationalCosmos_DerivedConstants_L2_pageCount;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqPhiCoord___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqCell___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqRes96___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162____boxed(lean_object*, lean_object*);
extern lean_object* l_ComputationalCosmos_DerivedConstants_L2_resonanceCount;
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqPage(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; 
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqPage___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l_ComputationalCosmos_Tier1_instDecidableEqPage(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_Page_zero() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(0u);
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Page_ofNat(lean_object* x_1) {
_start:
{
lean_object* x_2; lean_object* x_3; 
x_2 = l_ComputationalCosmos_DerivedConstants_L2_pageCount;
x_3 = lean_nat_mod(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Page_ofNat___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier1_Page_ofNat(x_1);
lean_dec(x_1);
return x_2;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqByte(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; 
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqByte___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l_ComputationalCosmos_Tier1_instDecidableEqByte(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_Byte_zero() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(0u);
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Byte_ofNat(lean_object* x_1) {
_start:
{
lean_object* x_2; lean_object* x_3; 
x_2 = l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
x_3 = lean_nat_mod(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Byte_ofNat___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier1_Byte_ofNat(x_1);
lean_dec(x_1);
return x_2;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqRes96(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; 
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqRes96___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l_ComputationalCosmos_Tier1_instDecidableEqRes96(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_Res96_zero() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(0u);
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Res96_ofNat(lean_object* x_1) {
_start:
{
lean_object* x_2; lean_object* x_3; 
x_2 = l_ComputationalCosmos_DerivedConstants_L2_resonanceCount;
x_3 = lean_nat_mod(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_Res96_ofNat___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier1_Res96_ofNat(x_1);
lean_dec(x_1);
return x_2;
}
}
LEAN_EXPORT uint8_t l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162_(lean_object* x_1, lean_object* x_2) {
_start:
{
lean_object* x_3; lean_object* x_4; lean_object* x_5; lean_object* x_6; uint8_t x_7; 
x_3 = lean_ctor_get(x_1, 0);
x_4 = lean_ctor_get(x_1, 1);
x_5 = lean_ctor_get(x_2, 0);
x_6 = lean_ctor_get(x_2, 1);
x_7 = lean_nat_dec_eq(x_3, x_5);
if (x_7 == 0)
{
uint8_t x_8; 
x_8 = 0;
return x_8;
}
else
{
uint8_t x_9; 
x_9 = lean_nat_dec_eq(x_4, x_6);
return x_9;
}
}
}
LEAN_EXPORT lean_object* l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162____boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162_(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqPhiCoord(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; 
x_3 = l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162_(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqPhiCoord___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l_ComputationalCosmos_Tier1_instDecidableEqPhiCoord(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_Tier1_Page_zero;
x_2 = l_ComputationalCosmos_Tier1_Byte_zero;
x_3 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_PhiCoord_origin() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1;
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_PhiCoord_ofNat(lean_object* x_1, lean_object* x_2) {
_start:
{
lean_object* x_3; lean_object* x_4; lean_object* x_5; lean_object* x_6; lean_object* x_7; 
x_3 = l_ComputationalCosmos_DerivedConstants_L2_pageCount;
x_4 = lean_nat_mod(x_1, x_3);
x_5 = l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
x_6 = lean_nat_mod(x_2, x_5);
x_7 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_7, 0, x_4);
lean_ctor_set(x_7, 1, x_6);
return x_7;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_PhiCoord_ofNat___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
lean_object* x_3; 
x_3 = l_ComputationalCosmos_Tier1_PhiCoord_ofNat(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
return x_3;
}
}
LEAN_EXPORT uint8_t l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356_(lean_object* x_1, lean_object* x_2) {
_start:
{
lean_object* x_3; lean_object* x_4; uint8_t x_5; lean_object* x_6; lean_object* x_7; uint8_t x_8; uint8_t x_9; 
x_3 = lean_ctor_get(x_1, 0);
x_4 = lean_ctor_get(x_1, 1);
x_5 = lean_ctor_get_uint8(x_1, sizeof(void*)*2);
x_6 = lean_ctor_get(x_2, 0);
x_7 = lean_ctor_get(x_2, 1);
x_8 = lean_ctor_get_uint8(x_2, sizeof(void*)*2);
x_9 = l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqPhiCoord____x40_ComputationalCosmos_Tier1_Primitives___hyg_162_(x_3, x_6);
if (x_9 == 0)
{
uint8_t x_10; 
x_10 = 0;
return x_10;
}
else
{
uint8_t x_11; 
x_11 = lean_nat_dec_eq(x_4, x_7);
if (x_11 == 0)
{
uint8_t x_12; 
x_12 = 0;
return x_12;
}
else
{
uint8_t x_13; 
x_13 = l_ComputationalCosmos_Foundation_instDecidableEqTrialityIndex(x_5, x_8);
return x_13;
}
}
}
}
LEAN_EXPORT lean_object* l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356____boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356_(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_instDecidableEqCell(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; 
x_3 = l___private_ComputationalCosmos_Tier1_Primitives_0__ComputationalCosmos_Tier1_decEqCell____x40_ComputationalCosmos_Tier1_Primitives___hyg_356_(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_instDecidableEqCell___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; lean_object* x_4; 
x_3 = l_ComputationalCosmos_Tier1_instDecidableEqCell(x_1, x_2);
lean_dec(x_2);
lean_dec(x_1);
x_4 = lean_box(x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_Cell_default___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; uint8_t x_3; lean_object* x_4; 
x_1 = l_ComputationalCosmos_Tier1_PhiCoord_origin;
x_2 = l_ComputationalCosmos_Tier1_Res96_zero;
x_3 = 0;
x_4 = lean_alloc_ctor(0, 2, 1);
lean_ctor_set(x_4, 0, x_1);
lean_ctor_set(x_4, 1, x_2);
lean_ctor_set_uint8(x_4, sizeof(void*)*2, x_3);
return x_4;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_Cell_default() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Tier1_Cell_default___closed__1;
return x_1;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier1_crush(lean_object* x_1) {
_start:
{
lean_object* x_2; uint8_t x_3; 
x_2 = lean_unsigned_to_nat(48u);
x_3 = lean_nat_dec_lt(x_1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_crush___boxed(lean_object* x_1) {
_start:
{
uint8_t x_2; lean_object* x_3; 
x_2 = l_ComputationalCosmos_Tier1_crush(x_1);
lean_dec(x_1);
x_3 = lean_box(x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_mirror(lean_object* x_1) {
_start:
{
lean_object* x_2; uint8_t x_3; 
x_2 = lean_unsigned_to_nat(0u);
x_3 = lean_nat_dec_eq(x_1, x_2);
if (x_3 == 0)
{
lean_object* x_4; lean_object* x_5; 
x_4 = lean_unsigned_to_nat(96u);
x_5 = lean_nat_sub(x_4, x_1);
return x_5;
}
else
{
lean_inc(x_1);
return x_1;
}
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier1_mirror___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier1_mirror(x_1);
lean_dec(x_1);
return x_2;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_pageCount;
x_2 = l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; uint8_t x_3; 
x_1 = l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1;
x_2 = lean_unsigned_to_nat(12288u);
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1() {
_start:
{
uint8_t x_1; 
x_1 = l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__2;
return x_1;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_Foundation_Basic(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_Foundation_Triality(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_DerivedConstants_Level2(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_ComputationalCosmos_Tier1_Primitives(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_Foundation_Basic(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_Foundation_Triality(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_DerivedConstants_Level2(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_ComputationalCosmos_Tier1_Page_zero = _init_l_ComputationalCosmos_Tier1_Page_zero();
lean_mark_persistent(l_ComputationalCosmos_Tier1_Page_zero);
l_ComputationalCosmos_Tier1_Byte_zero = _init_l_ComputationalCosmos_Tier1_Byte_zero();
lean_mark_persistent(l_ComputationalCosmos_Tier1_Byte_zero);
l_ComputationalCosmos_Tier1_Res96_zero = _init_l_ComputationalCosmos_Tier1_Res96_zero();
lean_mark_persistent(l_ComputationalCosmos_Tier1_Res96_zero);
l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1 = _init_l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier1_PhiCoord_origin___closed__1);
l_ComputationalCosmos_Tier1_PhiCoord_origin = _init_l_ComputationalCosmos_Tier1_PhiCoord_origin();
lean_mark_persistent(l_ComputationalCosmos_Tier1_PhiCoord_origin);
l_ComputationalCosmos_Tier1_Cell_default___closed__1 = _init_l_ComputationalCosmos_Tier1_Cell_default___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier1_Cell_default___closed__1);
l_ComputationalCosmos_Tier1_Cell_default = _init_l_ComputationalCosmos_Tier1_Cell_default();
lean_mark_persistent(l_ComputationalCosmos_Tier1_Cell_default);
l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1 = _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__1);
l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__2 = _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1___closed__2();
l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1 = _init_l_ComputationalCosmos_Tier1_boundary__cell__count___nativeDecide__1();
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
