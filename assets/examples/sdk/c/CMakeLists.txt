cmake_minimum_required(VERSION 3.16)
project(zatca_demo LANGUAGES C)

# The unpacked fatoora-ffi-* archive.
set(FATOORA_DIR "${CMAKE_SOURCE_DIR}/fatoora" CACHE PATH "Folder of the fatoority archive")
find_library(FATOORA_LIBRARY NAMES fatoora_ffi fatoora_ffi.dll PATHS "${FATOORA_DIR}" NO_DEFAULT_PATH REQUIRED)

add_library(fatoora STATIC "${FATOORA_DIR}/src/fatoora.c")
target_include_directories(fatoora PUBLIC "${FATOORA_DIR}/include")
target_link_libraries(fatoora PUBLIC "${FATOORA_LIBRARY}")

add_executable(quickstart quickstart.c)
target_link_libraries(quickstart PRIVATE fatoora)
