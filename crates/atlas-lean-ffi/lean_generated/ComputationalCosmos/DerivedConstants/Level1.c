// Lean compiler output
// Module: ComputationalCosmos.DerivedConstants.Level1
// Imports: Init ComputationalCosmos.DerivedConstants.Level0 ComputationalCosmos.Foundation.Basic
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
static uint8_t l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__2;
extern lean_object* l_ComputationalCosmos_DerivedConstants_L0_triality;
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
static lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1;
extern lean_object* l_ComputationalCosmos_DerivedConstants_L0_octonionDim;
lean_object* l_ComputationalCosmos_Foundation_factorial(lean_object*);
LEAN_EXPORT uint64_t lean_centralCharge(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L1_constants;
static lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1;
static lean_object* l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1;
LEAN_EXPORT uint8_t l_ComputationalCosmos_DerivedConstants_L1_centralCharge__necessity;
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
lean_object* lean_nat_mul(lean_object*, lean_object*);
LEAN_EXPORT uint8_t l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralChargeFFI___boxed(lean_object*);
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L0_triality;
x_2 = l_ComputationalCosmos_DerivedConstants_L0_octonionDim;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1;
return x_1;
}
}
LEAN_EXPORT uint64_t lean_centralCharge(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 24;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralChargeFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_centralCharge(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__necessity() {
_start:
{
uint8_t x_1; 
x_1 = 1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; 
x_1 = lean_unsigned_to_nat(4u);
x_2 = l_ComputationalCosmos_Foundation_factorial(x_1);
return x_2;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; uint8_t x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_2 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1;
x_3 = lean_nat_dec_eq(x_1, x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1() {
_start:
{
uint8_t x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__2;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_box(0);
x_2 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_3 = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(x_3, 0, x_2);
lean_ctor_set(x_3, 1, x_1);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L1_constants() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1;
return x_1;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_DerivedConstants_Level0(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_Foundation_Basic(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_ComputationalCosmos_DerivedConstants_Level1(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_DerivedConstants_Level0(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_Foundation_Basic(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L1_centralCharge___closed__1);
l_ComputationalCosmos_DerivedConstants_L1_centralCharge = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L1_centralCharge);
l_ComputationalCosmos_DerivedConstants_L1_centralCharge__necessity = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__necessity();
l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__1);
l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__2 = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1___closed__2();
l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1 = _init_l_ComputationalCosmos_DerivedConstants_L1_centralCharge__factorial___nativeDecide__1();
l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L1_constants___closed__1);
l_ComputationalCosmos_DerivedConstants_L1_constants = _init_l_ComputationalCosmos_DerivedConstants_L1_constants();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L1_constants);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
