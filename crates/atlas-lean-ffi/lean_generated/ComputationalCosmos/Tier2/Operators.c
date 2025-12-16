// Lean compiler output
// Module: ComputationalCosmos.Tier2.Operators
// Imports: Init ComputationalCosmos.Tier1.Primitives ComputationalCosmos.Tier1.Boundary ComputationalCosmos.DerivedConstants.Level3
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
static uint8_t l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__3;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicRestrict(lean_object*);
extern lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
static lean_object* l_ComputationalCosmos_Tier2_holographicRestrict___closed__1;
static lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3;
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicLift___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicLift(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_standardLift;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1___boxed(lean_object*);
lean_object* lean_nat_div(lean_object*, lean_object*);
extern lean_object* l_ComputationalCosmos_DerivedConstants_L3_boundarySize;
static lean_object* l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicRestrict___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_standardGriess;
static lean_object* l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1;
static uint8_t l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__4;
static lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_lambdaOp___boxed(lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier2_lambdaOp(lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1;
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
static lean_object* l_ComputationalCosmos_Tier2_standardLift___closed__1;
uint8_t lean_nat_dec_lt(lean_object*, lean_object*);
lean_object* lean_nat_mod(lean_object*, lean_object*);
static lean_object* l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3;
static lean_object* l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_standardRestrict;
static lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2;
lean_object* lean_nat_sub(lean_object*, lean_object*);
lean_object* lean_nat_mul(lean_object*, lean_object*);
static lean_object* l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2(lean_object*);
static lean_object* l_ComputationalCosmos_Tier2_standardRestrict___closed__1;
lean_object* lean_nat_add(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier2_thickening__layers___nativeDecide__1;
static lean_object* _init_l_ComputationalCosmos_Tier2_standardGriess() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(196884u);
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicLift(lean_object* x_1) {
_start:
{
lean_object* x_2; lean_object* x_3; lean_object* x_4; lean_object* x_5; lean_object* x_6; 
x_2 = lean_ctor_get(x_1, 0);
x_3 = lean_unsigned_to_nat(256u);
x_4 = lean_nat_mul(x_2, x_3);
x_5 = lean_ctor_get(x_1, 1);
x_6 = lean_nat_add(x_4, x_5);
lean_dec(x_4);
return x_6;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicLift___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier2_holographicLift(x_1);
lean_dec(x_1);
return x_2;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_standardLift___closed__1() {
_start:
{
lean_object* x_1; 
x_1 = lean_alloc_closure((void*)(l_ComputationalCosmos_Tier2_holographicLift___boxed), 1, 0);
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_standardLift() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Tier2_standardLift___closed__1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_holographicRestrict___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; 
x_1 = lean_unsigned_to_nat(0u);
x_2 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_2, 0, x_1);
lean_ctor_set(x_2, 1, x_1);
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicRestrict(lean_object* x_1) {
_start:
{
lean_object* x_2; uint8_t x_3; 
x_2 = lean_unsigned_to_nat(12288u);
x_3 = lean_nat_dec_lt(x_1, x_2);
if (x_3 == 0)
{
lean_object* x_4; uint8_t x_5; 
x_4 = lean_unsigned_to_nat(49152u);
x_5 = lean_nat_dec_lt(x_1, x_4);
if (x_5 == 0)
{
lean_object* x_6; uint8_t x_7; 
x_6 = lean_unsigned_to_nat(196608u);
x_7 = lean_nat_dec_lt(x_1, x_6);
if (x_7 == 0)
{
lean_object* x_8; 
x_8 = l_ComputationalCosmos_Tier2_holographicRestrict___closed__1;
return x_8;
}
else
{
lean_object* x_9; lean_object* x_10; lean_object* x_11; lean_object* x_12; lean_object* x_13; lean_object* x_14; 
x_9 = lean_nat_sub(x_1, x_4);
x_10 = lean_nat_mod(x_9, x_2);
lean_dec(x_9);
x_11 = lean_unsigned_to_nat(256u);
x_12 = lean_nat_div(x_10, x_11);
x_13 = lean_nat_mod(x_10, x_11);
lean_dec(x_10);
x_14 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_14, 0, x_12);
lean_ctor_set(x_14, 1, x_13);
return x_14;
}
}
else
{
lean_object* x_15; lean_object* x_16; lean_object* x_17; lean_object* x_18; lean_object* x_19; lean_object* x_20; 
x_15 = lean_nat_sub(x_1, x_2);
x_16 = lean_nat_mod(x_15, x_2);
lean_dec(x_15);
x_17 = lean_unsigned_to_nat(256u);
x_18 = lean_nat_div(x_16, x_17);
x_19 = lean_nat_mod(x_16, x_17);
lean_dec(x_16);
x_20 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_20, 0, x_18);
lean_ctor_set(x_20, 1, x_19);
return x_20;
}
}
else
{
lean_object* x_21; lean_object* x_22; lean_object* x_23; lean_object* x_24; 
x_21 = lean_unsigned_to_nat(256u);
x_22 = lean_nat_div(x_1, x_21);
x_23 = lean_nat_mod(x_1, x_21);
x_24 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_24, 0, x_22);
lean_ctor_set(x_24, 1, x_23);
return x_24;
}
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_holographicRestrict___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier2_holographicRestrict(x_1);
lean_dec(x_1);
return x_2;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_standardRestrict___closed__1() {
_start:
{
lean_object* x_1; 
x_1 = lean_alloc_closure((void*)(l_ComputationalCosmos_Tier2_holographicRestrict___boxed), 1, 0);
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_standardRestrict() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Tier2_standardRestrict___closed__1;
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1(lean_object* x_1) {
_start:
{
lean_inc(x_1);
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2(lean_object* x_1) {
_start:
{
lean_inc(x_1);
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1() {
_start:
{
lean_object* x_1; 
x_1 = lean_alloc_closure((void*)(l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2___boxed), 1, 0);
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2() {
_start:
{
lean_object* x_1; 
x_1 = lean_alloc_closure((void*)(l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1___boxed), 1, 0);
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1;
x_2 = l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2;
x_3 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3;
return x_1;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__1(x_1);
lean_dec(x_1);
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2___boxed(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = l_ComputationalCosmos_Tier2_liftRestrictAdjunction___elambda__2(x_1);
lean_dec(x_1);
return x_2;
}
}
LEAN_EXPORT uint8_t l_ComputationalCosmos_Tier2_lambdaOp(lean_object* x_1) {
_start:
{
lean_object* x_2; lean_object* x_3; uint8_t x_4; 
x_2 = lean_ctor_get(x_1, 1);
x_3 = lean_unsigned_to_nat(48u);
x_4 = lean_nat_dec_lt(x_2, x_3);
return x_4;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Tier2_lambdaOp___boxed(lean_object* x_1) {
_start:
{
uint8_t x_2; lean_object* x_3; 
x_2 = l_ComputationalCosmos_Tier2_lambdaOp(x_1);
lean_dec(x_1);
x_3 = lean_box(x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_unsigned_to_nat(16u);
x_2 = l_ComputationalCosmos_DerivedConstants_L3_boundarySize;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1;
x_2 = lean_unsigned_to_nat(276u);
x_3 = lean_nat_add(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__3() {
_start:
{
lean_object* x_1; lean_object* x_2; uint8_t x_3; 
x_1 = lean_unsigned_to_nat(196884u);
x_2 = l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2;
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1() {
_start:
{
uint8_t x_1; 
x_1 = l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__3;
return x_1;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier2_thickening__layers___nativeDecide__1() {
_start:
{
uint8_t x_1; 
x_1 = 1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_2 = lean_unsigned_to_nat(1u);
x_3 = lean_nat_sub(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_2 = l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2;
x_2 = lean_unsigned_to_nat(2u);
x_3 = lean_nat_div(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__4() {
_start:
{
lean_object* x_1; lean_object* x_2; uint8_t x_3; 
x_1 = lean_unsigned_to_nat(276u);
x_2 = l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3;
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1() {
_start:
{
uint8_t x_1; 
x_1 = l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__4;
return x_1;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_Tier1_Primitives(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_Tier1_Boundary(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_DerivedConstants_Level3(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_ComputationalCosmos_Tier2_Operators(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_Tier1_Primitives(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_Tier1_Boundary(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_DerivedConstants_Level3(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_ComputationalCosmos_Tier2_standardGriess = _init_l_ComputationalCosmos_Tier2_standardGriess();
lean_mark_persistent(l_ComputationalCosmos_Tier2_standardGriess);
l_ComputationalCosmos_Tier2_standardLift___closed__1 = _init_l_ComputationalCosmos_Tier2_standardLift___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_standardLift___closed__1);
l_ComputationalCosmos_Tier2_standardLift = _init_l_ComputationalCosmos_Tier2_standardLift();
lean_mark_persistent(l_ComputationalCosmos_Tier2_standardLift);
l_ComputationalCosmos_Tier2_holographicRestrict___closed__1 = _init_l_ComputationalCosmos_Tier2_holographicRestrict___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_holographicRestrict___closed__1);
l_ComputationalCosmos_Tier2_standardRestrict___closed__1 = _init_l_ComputationalCosmos_Tier2_standardRestrict___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_standardRestrict___closed__1);
l_ComputationalCosmos_Tier2_standardRestrict = _init_l_ComputationalCosmos_Tier2_standardRestrict();
lean_mark_persistent(l_ComputationalCosmos_Tier2_standardRestrict);
l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1 = _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__1);
l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2 = _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2();
lean_mark_persistent(l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__2);
l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3 = _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3();
lean_mark_persistent(l_ComputationalCosmos_Tier2_liftRestrictAdjunction___closed__3);
l_ComputationalCosmos_Tier2_liftRestrictAdjunction = _init_l_ComputationalCosmos_Tier2_liftRestrictAdjunction();
lean_mark_persistent(l_ComputationalCosmos_Tier2_liftRestrictAdjunction);
l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1 = _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__1);
l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2 = _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2();
lean_mark_persistent(l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__2);
l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__3 = _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1___closed__3();
l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1 = _init_l_ComputationalCosmos_Tier2_holographic__dim___nativeDecide__1();
l_ComputationalCosmos_Tier2_thickening__layers___nativeDecide__1 = _init_l_ComputationalCosmos_Tier2_thickening__layers___nativeDecide__1();
l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1 = _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__1);
l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2 = _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2();
lean_mark_persistent(l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__2);
l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3 = _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3();
lean_mark_persistent(l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__3);
l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__4 = _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1___closed__4();
l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1 = _init_l_ComputationalCosmos_Tier2_correction__binomial___nativeDecide__1();
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
