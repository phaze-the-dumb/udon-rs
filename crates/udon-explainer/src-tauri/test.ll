; ModuleID = '../../../test.cpp'
source_filename = "../../../test.cpp"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

; Function Attrs: mustprogress noinline nounwind optnone sspstrong uwtable
define dso_local noundef float @_Z4testv() #0 {
  ret float 0x3FB99999A0000000
}

; Function Attrs: mustprogress noinline optnone sspstrong uwtable
define dso_local void @Start() #1 {
  %1 = alloca float, align 4
  %2 = alloca i32, align 4
  %3 = call noundef float @_Z4testv()
  store float %3, ptr %1, align 4
  store i32 0, ptr %2, align 4
  br label %4

4:                                                ; preds = %12, %0
  %5 = load i32, ptr %2, align 4
  %6 = icmp slt i32 %5, 5
  br i1 %6, label %7, label %15

7:                                                ; preds = %4
  %8 = load float, ptr %1, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %8)
  %9 = load float, ptr %1, align 4
  %10 = fadd float %9, 1.000000e+00
  store float %10, ptr %1, align 4
  %11 = load float, ptr %1, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %11)
  br label %12

12:                                               ; preds = %7
  %13 = load i32, ptr %2, align 4
  %14 = add nsw i32 %13, 1
  store i32 %14, ptr %2, align 4
  br label %4, !llvm.loop !6

15:                                               ; preds = %4
  ret void
}

declare void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef) #2

attributes #0 = { mustprogress noinline nounwind optnone sspstrong uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { mustprogress noinline optnone sspstrong uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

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
