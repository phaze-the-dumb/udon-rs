#include "test.hpp"

using namespace UnityEngine;

extern "C" void Start(){
  float x = 0.1f;

  Debug::Log(x);
  x += 1.0f;
  Debug::Log(x);
} 