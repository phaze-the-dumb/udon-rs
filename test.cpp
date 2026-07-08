#include "test.hpp"

using namespace UnityEngine;

int main(){
  float x = 5.5;

  Debug::Log(&x);
  x += 1;
  Debug::Log(&x);

  return 0;
}