// Lean compiler output
// Module: ComputationalCosmos.DerivedConstants.Level2
// Imports: Init ComputationalCosmos.DerivedConstants.Level1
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
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
LEAN_EXPORT uint64_t lean_pages(lean_object*);
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1;
extern lean_object* l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_pageCountFFI___boxed(lean_object*);
extern lean_object* l_ComputationalCosmos_DerivedConstants_L0_octonionDim;
LEAN_EXPORT uint8_t l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage__necessity;
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_constants;
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1;
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2;
lean_object* lean_nat_pow(lean_object*, lean_object*);
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3;
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1;
LEAN_EXPORT uint8_t l_ComputationalCosmos_DerivedConstants_L2_resonanceCount__necessity;
LEAN_EXPORT uint8_t l_ComputationalCosmos_DerivedConstants_L2_pageCount__necessity;
static lean_object* l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1;
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_resonanceCountFFI___boxed(lean_object*);
lean_object* lean_nat_mul(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_pageCount;
LEAN_EXPORT uint64_t lean_bytes(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_bytesPerPageFFI___boxed(lean_object*);
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_resonanceCount;
LEAN_EXPORT uint64_t lean_resonance(lean_object*);
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_unsigned_to_nat(2u);
x_2 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1;
return x_1;
}
}
LEAN_EXPORT uint64_t lean_pages(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 48;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_pageCountFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_pages(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount__necessity() {
_start:
{
uint8_t x_1; 
x_1 = 1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_unsigned_to_nat(4u);
x_2 = l_ComputationalCosmos_DerivedConstants_L1_centralCharge;
x_3 = lean_nat_mul(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1;
return x_1;
}
}
LEAN_EXPORT uint64_t lean_resonance(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 96;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_resonanceCountFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_resonance(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount__necessity() {
_start:
{
uint8_t x_1; 
x_1 = 1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_unsigned_to_nat(2u);
x_2 = l_ComputationalCosmos_DerivedConstants_L0_octonionDim;
x_3 = lean_nat_pow(x_1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1;
return x_1;
}
}
LEAN_EXPORT uint64_t lean_bytes(lean_object* x_1) {
_start:
{
uint64_t x_2; 
lean_dec(x_1);
x_2 = 256;
return x_2;
}
}
LEAN_EXPORT lean_object* l_ComputationalCosmos_DerivedConstants_L2_bytesPerPageFFI___boxed(lean_object* x_1) {
_start:
{
uint64_t x_2; lean_object* x_3; 
x_2 = lean_bytes(x_1);
x_3 = lean_box_uint64(x_2);
return x_3;
}
}
static uint8_t _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage__necessity() {
_start:
{
uint8_t x_1; 
x_1 = 1;
return x_1;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = lean_box(0);
x_2 = l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage;
x_3 = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(x_3, 0, x_2);
lean_ctor_set(x_3, 1, x_1);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_resonanceCount;
x_2 = l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1;
x_3 = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_pageCount;
x_2 = l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2;
x_3 = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
static lean_object* _init_l_ComputationalCosmos_DerivedConstants_L2_constants() {
_start:
{
lean_object* x_1; 
x_1 = l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3;
return x_1;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
lean_object* initialize_ComputationalCosmos_DerivedConstants_Level1(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_ComputationalCosmos_DerivedConstants_Level2(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_ComputationalCosmos_DerivedConstants_Level1(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_pageCount___closed__1);
l_ComputationalCosmos_DerivedConstants_L2_pageCount = _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_pageCount);
l_ComputationalCosmos_DerivedConstants_L2_pageCount__necessity = _init_l_ComputationalCosmos_DerivedConstants_L2_pageCount__necessity();
l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_resonanceCount___closed__1);
l_ComputationalCosmos_DerivedConstants_L2_resonanceCount = _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_resonanceCount);
l_ComputationalCosmos_DerivedConstants_L2_resonanceCount__necessity = _init_l_ComputationalCosmos_DerivedConstants_L2_resonanceCount__necessity();
l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage___closed__1);
l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage = _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage);
l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage__necessity = _init_l_ComputationalCosmos_DerivedConstants_L2_bytesPerPage__necessity();
l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1 = _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_constants___closed__1);
l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2 = _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_constants___closed__2);
l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3 = _init_l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_constants___closed__3);
l_ComputationalCosmos_DerivedConstants_L2_constants = _init_l_ComputationalCosmos_DerivedConstants_L2_constants();
lean_mark_persistent(l_ComputationalCosmos_DerivedConstants_L2_constants);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
