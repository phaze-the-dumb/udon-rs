#include "test.hpp"

using namespace UnityEngine;

extern "C" void Start(){
  float i = 0.1f;

  while(i < 5.0f){
    Debug::Log(i);
    i++;
  }
}