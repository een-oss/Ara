cmake_minimum_required(VERSION 3.22)
project(ara_voice CXX C)

# whisper.cpp as a subdirectory (git submodule at native/whisper.cpp, MIT).
# Static libs, no tests/examples.
set(WHISPER_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(WHISPER_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
set(WHISPER_BUILD_SERVER OFF CACHE BOOL "" FORCE)
set(BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
set(GGML_OPENMP OFF CACHE BOOL "" FORCE)
add_subdirectory(whisper.cpp)

add_library(ara_voice SHARED ara_voice_jni.cpp)
target_link_libraries(ara_voice PRIVATE whisper ggml log)
