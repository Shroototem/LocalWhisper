// LocalWhisper: the Rust side names this function of a model family that is left out here. Nobody
// calls it, which is enough for the linker on Linux, but not for the one that makes Windows programs.
#ifdef _WIN32
#include "transcribe/nemotron3_diar.h"

#include <cstdlib>

void transcribe_nemotron3_diar_diarize_ext_init(struct transcribe_nemotron3_diar_diarize_ext *) {
    std::abort();
}
#endif
