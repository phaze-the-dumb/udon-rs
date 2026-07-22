; ModuleID = '../../../test.cpp'
source_filename = "../../../test.cpp"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

; Function Attrs: mustprogress noinline optnone sspstrong uwtable
define dso_local void @Start() #0 {
  %1 = alloca float, align 4
  store float 0x3FB99999A0000000, ptr %1, align 4
  br label %2

2:                                                ; preds = %5, %0
  %3 = load float, ptr %1, align 4
  %4 = fcmp olt float %3, 5.000000e+00
  br i1 %4, label %5, label %9

5:                                                ; preds = %2
  %6 = load float, ptr %1, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %6)
  %7 = load float, ptr %1, align 4
  %8 = fadd float %7, 1.000000e+00
  store float %8, ptr %1, align 4
  br label %2, !llvm.loop !6

9:                                                ; preds = %2
  ret void
}

declare void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef) #1

attributes #0 = { mustprogress noinline optnone sspstrong uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.module.flags = !{!0, !1, !2, !3, !4}
!llvm.ident = !{!5}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{i32 7, !"frame-pointer", i32 2}
!5 = !{!"clang version 22.1.8"}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
