// Lets a program built on a new system start on one with glibc 2.35 and GCC 12's libstdc++, such as
// Ubuntu 22.04. The linker would pick the newest version of each function below, so these take their
// place and call the old one. build.sh checks that nothing newer slips in.

#include <cstdarg>
#include <cstddef>
#include <string>

#define OLD(name) __asm__(name)

// glibc 2.38: the same, but also reading 0b101 as a number.
extern "C" {
long old_strtol(const char *, char **, int) OLD("strtol");
long long old_strtoll(const char *, char **, int) OLD("strtoll");
unsigned long old_strtoul(const char *, char **, int) OLD("strtoul");
unsigned long long old_strtoull(const char *, char **, int) OLD("strtoull");
int old_vsscanf(const char *, const char *, va_list) OLD("vsscanf");

long __isoc23_strtol(const char *s, char **end, int base) { return old_strtol(s, end, base); }
long long __isoc23_strtoll(const char *s, char **end, int base) {
    return old_strtoll(s, end, base);
}
unsigned long __isoc23_strtoul(const char *s, char **end, int base) {
    return old_strtoul(s, end, base);
}
unsigned long long __isoc23_strtoull(const char *s, char **end, int base) {
    return old_strtoull(s, end, base);
}
int __isoc23_sscanf(const char *s, const char *format, ...) {
    va_list args;
    va_start(args, format);
    int found = old_vsscanf(s, format, args);
    va_end(args);
    return found;
}
}

// glibc 2.43: the same, but no longer setting errno the old way.
__asm__(".symver old_acosf, acosf@GLIBC_2.2.5");
__asm__(".symver old_atan2f, atan2f@GLIBC_2.2.5");
__asm__(".symver old_log10f, log10f@GLIBC_2.2.5");
extern "C" {
float old_acosf(float);
float old_atan2f(float, float);
float old_log10f(float);

float acosf(float x) { return old_acosf(x); }
float atan2f(float y, float x) { return old_atan2f(y, x); }
float log10f(float x) { return old_log10f(x); }
}

// glibc 2.39: Rust only uses these when a program asks for a pidfd, which this one does not.
extern "C" {
int pidfd_spawnp(...) { return 38; /* ENOSYS */ }
int pidfd_getpid(int) { return -1; }
}

// GCC 13: a part of std::string that moved into the library.
template void std::string::_M_replace_cold(char *, std::size_t, const char *, std::size_t,
                                           std::size_t);
