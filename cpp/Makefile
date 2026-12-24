ifeq ($(origin CXX),default)
CXX := g++
endif
CXXFLAGS ?= -std=c++17 -O2 -Wall -Wextra -Wpedantic
CPPFLAGS ?= -Iinclude
BUILD_DIR := build
LIB_SOURCE := src/digitwise_negation.cpp

.PHONY: all test bench clean

all: $(BUILD_DIR)/d7-tests $(BUILD_DIR)/d7-bench

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

$(BUILD_DIR)/d7-tests: $(LIB_SOURCE) tests/test_main.cpp include/digitwise_negation.hpp | $(BUILD_DIR)
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) $(LIB_SOURCE) tests/test_main.cpp -o $@

$(BUILD_DIR)/d7-bench: $(LIB_SOURCE) src/bench.cpp include/digitwise_negation.hpp | $(BUILD_DIR)
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) $(LIB_SOURCE) src/bench.cpp -o $@

test: $(BUILD_DIR)/d7-tests
	./$(BUILD_DIR)/d7-tests

bench: $(BUILD_DIR)/d7-bench
	./$(BUILD_DIR)/d7-bench

clean:
	rm -rf $(BUILD_DIR)
