CXX ?= g++
CXXFLAGS ?= -O2 -std=c++17 -Wall -Wextra -pedantic
OPENSSL_CFLAGS ?= $(shell pkg-config --cflags openssl 2>/dev/null)
OPENSSL_LIBS ?= $(shell pkg-config --libs openssl 2>/dev/null || echo -lssl -lcrypto)
NPM ?= npm

ifeq ($(OS),Windows_NT)
  EXE := build/crypto.exe
  RUN := ./build/crypto.exe
else
  EXE := build/crypto
  RUN := ./build/crypto
endif

MANIFEST ?= resources.conf
KEY_RS ?= src-tauri/src/utils/crypto/key.rs
KEY_TMP ?= src-tauri/build_key.tmp

.PHONY: all crypto pack tauri-build clean
all: pack tauri-build

crypto: $(EXE)

$(EXE): tools/crypto.cpp
	mkdir -p build
	$(CXX) $(CXXFLAGS) $(OPENSSL_CFLAGS) $< -o $@ $(OPENSSL_LIBS)

# 打包器必须与当前工具链的 C++ 运行时保持一致：若 build/crypto 是旧编译器产物，
# 在 MSYS2 升级 libstdc++ 后会因缺少旧 ABI 符号而无法加载（sh 会把加载失败报成 127）。
# 该工具很小，pack 前强制重新编译，避免沿用陈旧的二进制。
pack:
	$(MAKE) -B $(EXE)
	$(RUN) --manifest="$(MANIFEST)" --key-out="$(KEY_RS)" --key-tmp="$(KEY_TMP)"

tauri-build:
	$(NPM) run tauri build

tauri-dev:
	$(NPM) run tauri dev

clean:
	rm -rf build
	-rm -f "$(KEY_TMP)" "$(KEY_RS)"
