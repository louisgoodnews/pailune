//! The makefile and source templates of a C++ ASI project.

/// The `makefile` file of the asicpp project template.
pub(super) fn asicpp_makefile(clean_name: &str) -> String {
    format!(
        r#"# {clean_name} Makefile — MinGW-w64 Cross Compilation
CXX = x86_64-w64-mingw32-g++
CXXFLAGS = -O3 -Wall -std=c++20 -static -static-libgcc -static-libstdc++
LDFLAGS = -shared
TARGET = build/{clean_name}.asi
SRCS = src/main.cpp

all: $(TARGET)

$(TARGET): $(SRCS)
	@mkdir -p build
	$(CXX) $(CXXFLAGS) $(LDFLAGS) -o $@ $^

clean:
	rm -rf build

.PHONY: all clean
"#
    )
}

/// The `cpp_code` file of the asicpp project template.
pub(super) fn asicpp_cpp_code(clean_name: &str) -> String {
    format!(
        r#"// {clean_name} — Crimson Desert ASI Plugin (C++ MinGW)
// Created with Pailune Modding SDK

#include <windows.h>
#include <iostream>
#include <fstream>
#include <vector>
#include <sstream>
#include <thread>
#include <chrono>

void Log(const std::string& msg) {{
    std::ofstream f("{clean_name}.log", std::ios::app);
    if (f.is_open()) {{
        f << "[{clean_name}] " << msg << std::endl;
    }}
}}

uintptr_t FindPattern(const char* pattern) {{
    HMODULE hModule = GetModuleHandleA(NULL);
    if (!hModule) return 0;

    PIMAGE_DOS_HEADER dos = (PIMAGE_DOS_HEADER)hModule;
    PIMAGE_NT_HEADERS nt = (PIMAGE_NT_HEADERS)((uintptr_t)hModule + dos->e_lfanew);
    uintptr_t base = (uintptr_t)hModule;
    size_t size = nt->OptionalHeader.SizeOfImage;

    std::vector<uint8_t> bytes;
    std::vector<bool> mask;
    std::istringstream stream(pattern);
    std::string token;
    while (stream >> token) {{
        if (token == "?" || token == "??") {{
            bytes.push_back(0);
            mask.push_back(false);
        }} else {{
            bytes.push_back((uint8_t)std::stoul(token, nullptr, 16));
            mask.push_back(true);
        }}
    }}

    if (bytes.empty() || bytes.size() > size) return 0;
    for (size_t i = 0; i <= size - bytes.size(); ++i) {{
        bool matches = true;
        for (size_t j = 0; j < bytes.size(); ++j) {{
            if (mask[j] && *(uint8_t*)(base + i + j) != bytes[j]) {{
                matches = false;
                break;
            }}
        }}
        if (matches) return base + i;
    }}
    return 0;
}}

bool PatchMemory(uintptr_t address, const unsigned char* bytes, size_t size) {{
    DWORD oldProtect;
    if (!VirtualProtect((LPVOID)address, size, PAGE_EXECUTE_READWRITE, &oldProtect)) {{
        return false;
    }}
    memcpy((void*)address, bytes, size);
    VirtualProtect((LPVOID)address, size, oldProtect, &oldProtect);
    return true;
}}

DWORD WINAPI PluginWorker(LPVOID lpParam) {{
    Log("Plugin attached to BlackSpace64.exe");
    std::this_thread::sleep_for(std::chrono::milliseconds(500));
    Log("Ready.");
    return 0;
}}

BOOL WINAPI DllMain(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpvReserved) {{
    if (fdwReason == DLL_PROCESS_ATTACH) {{
        DisableThreadLibraryCalls(hinstDLL);
        CreateThread(NULL, 0, PluginWorker, NULL, 0, NULL);
    }} else if (fdwReason == DLL_PROCESS_DETACH) {{
        Log("Plugin detached");
    }}
    return TRUE;
}}
"#
    )
}
