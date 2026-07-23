namespace UnityEngine{
  namespace Mathf{
    float Min(float val1, float val2) __asm__("EXTERN:UnityEngineMathf.__Min__SystemSingle_SystemSingle__SystemSingle");
  }

  namespace Debug{
    template <typename Any>
    void Log(Any obj) __asm__("EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid");
  }
}

char* strcat(char* obj1, char* obj2) __asm__("EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString");