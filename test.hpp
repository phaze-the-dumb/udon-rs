namespace UnityEngine{
  namespace Mathf{
    float Min(float val1, float val2) __asm__("EXTERN:UnityEngineMathf.__Min__SystemSingle_SystemSingle__SystemSingle");
  }

  namespace Debug{
    void Log(void* obj) __asm__("EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid");
  }
}