#include "test.hpp"

using namespace UnityEngine;

namespace PhazeUdon{
  template <typename T>
  void TestEq(char* test, T obj1, T obj2){
    if(obj1 == obj2){
      Debug::Log(strcat("SUCCESS ", test));
    } else{
      Debug::Log(strcat("SUCCESS ", test));
      Debug::Log(obj1);
      Debug::Log(obj2);
    }
  }
}

extern "C" void Start(){
  int testi = 2;
  PhazeUdon::TestEq("- Add", testi + 2, 4);
  PhazeUdon::TestEq("- Sub", testi - 4, -2);
  PhazeUdon::TestEq("- Mul", testi * 5, 10);
  PhazeUdon::TestEq("- SDiv", 20 / testi, 10);
  PhazeUdon::TestEq("- SRem", 11 % testi, 1);

  float testf = 1.5f;
  PhazeUdon::TestEq("- FAdd", testf + 1.0f, 2.5f);
  PhazeUdon::TestEq("- FSub", testf - 0.5f, 1.0f);
  PhazeUdon::TestEq("- FMul", testf * 10.0f, 15.0f);
  PhazeUdon::TestEq("- FDiv", 15.0f / testf, 10.0f);
  // PhazeUdon::TestEq("- FRem", 11.0f % testf, 1.0f); // -- Looks like c++ doesn't support % between floats?
}