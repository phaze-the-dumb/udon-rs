#include "test.hpp"

using namespace UnityEngine;

float test(){ return 0.1f; }

extern "C" void Start(){
  float x = test();

  for (int i = 0; i < 5; i++) {
    Debug::Log(x);
    x += 1.0f;
    Debug::Log(x);
  }
}