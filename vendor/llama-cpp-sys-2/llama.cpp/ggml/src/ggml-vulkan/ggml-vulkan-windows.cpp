// LocalWhisper: finds Vulkan when the program runs. Linked the usual way, the program would not even
// start on a PC without a graphics driver that brings Vulkan. There it runs on the processor instead.
#include <vulkan/vulkan.h>

#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static PFN_vkGetInstanceProcAddr        get_instance;
static PFN_vkGetDeviceProcAddr          get_device;
static PFN_vkGetPhysicalDeviceFeatures2 get_features;
static PFN_vkCmdCopyBuffer              copy_buffer;

bool localwhisper_load_vulkan() {
    static const bool loaded = [] {
        // Only the one that belongs to Windows, never a file from the folder of the program.
        HMODULE vulkan = LoadLibraryExW(L"vulkan-1.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
        if (!vulkan) {
            return false;
        }
        const auto find = [&](const char * name) { return (void *) GetProcAddress(vulkan, name); };
        get_instance = (PFN_vkGetInstanceProcAddr) find("vkGetInstanceProcAddr");
        get_device   = (PFN_vkGetDeviceProcAddr) find("vkGetDeviceProcAddr");
        get_features = (PFN_vkGetPhysicalDeviceFeatures2) find("vkGetPhysicalDeviceFeatures2");
        copy_buffer  = (PFN_vkCmdCopyBuffer) find("vkCmdCopyBuffer");
        return get_instance && get_device && get_features && copy_buffer;
    }();
    return loaded;
}

// The functions that ggml calls by name. It asks for all others through the first two.
extern "C" {
PFN_vkVoidFunction VKAPI_CALL vkGetInstanceProcAddr(VkInstance instance, const char * name) {
    return get_instance(instance, name);
}
PFN_vkVoidFunction VKAPI_CALL vkGetDeviceProcAddr(VkDevice device, const char * name) {
    return get_device(device, name);
}
void VKAPI_CALL vkGetPhysicalDeviceFeatures2(VkPhysicalDevice device, VkPhysicalDeviceFeatures2 * features) {
    get_features(device, features);
}
void VKAPI_CALL vkCmdCopyBuffer(VkCommandBuffer commands, VkBuffer from, VkBuffer to, uint32_t count,
                                const VkBufferCopy * regions) {
    copy_buffer(commands, from, to, count, regions);
}
}
