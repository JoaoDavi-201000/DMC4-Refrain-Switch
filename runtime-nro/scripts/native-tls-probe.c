// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* Compile only: compare GCC default TPIDR_EL0 to devkitA64 -mtp=soft.
 * This is never linked into the game NRO and is never run on Switch.
 */
__thread unsigned native_tls_probe_value = 123;
unsigned native_tls_probe_read(void) { return native_tls_probe_value; }
void native_tls_probe_write(unsigned value) { native_tls_probe_value = value; }
