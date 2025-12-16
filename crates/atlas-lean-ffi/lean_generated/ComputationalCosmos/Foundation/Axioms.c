// Lean compiler output
// Module: ComputationalCosmos.Foundation.Axioms
// Imports: Init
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
LEAN_EXPORT uint64_t lean_octonionDim(lean_object*);
static lean_object* l_ComputationalCosmos_Foundation_axiomPair___closed__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_trialityFFI___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_octonionDimFFI___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_triality;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_octonionDim;
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_axiomPair;
LEAN_EXPORT uint64_t lean_triality(lean_object*);
static lean_object* _init_l_ComputationalCosmos_Foundation_triality() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(3u);
return x_1;
}
}
LEAN_EXPORT uint64_t lean_triality(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 3;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_trialityFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_triality(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Foundation_octonionDim() {
_start:
{
lean_object* x_1; 
x_1 = lean_unsigned_to_nat(8u);
return x_1;
}
}
LEAN_EXPORT uint64_t lean_octonionDim(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 8;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_Foundation_octonionDimFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_octonionDim(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Foundation_axiomPair___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_Foundation_triality;
x_2 = l_ComputationalCosmos_Foundation_octonionDim;
x_3 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_Foundation_axiomPair() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_Foundation_axiomPair___closed__1;
return x_1;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_ComputationalCosmos_Foundation_Axioms(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_ComputationalCosmos_Foundation_triality = _init_l_ComputationalCosmos_Foundation_triality();
lean_mark_persistent(l_ComputationalCosmos_Foundation_triality);
l_ComputationalCosmos_Foundation_octonionDim = _init_l_ComputationalCosmos_Foundation_octonionDim();
lean_mark_persistent(l_ComputationalCosmos_Foundation_octonionDim);
l_ComputationalCosmos_Foundation_axiomPair___closed__1 = _init_l_ComputationalCosmos_Foundation_axiomPair___closed__1();
lean_mark_persistent(l_ComputationalCosmos_Foundation_axiomPair___closed__1);
l_ComputationalCosmos_Foundation_axiomPair = _init_l_ComputationalCosmos_Foundation_axiomPair();
lean_mark_persistent(l_ComputationalCosmos_Foundation_axiomPair);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
