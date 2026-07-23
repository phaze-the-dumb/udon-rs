; ModuleID = '../../../test.cpp'
source_filename = "../../../test.cpp"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

$_ZN9PhazeUdon6TestEqIiEEvPcT_S2_ = comdat any

$_ZN9PhazeUdon6TestEqIfEEvPcT_S2_ = comdat any

@.str = private unnamed_addr constant [6 x i8] c"- Add\00", align 1
@.str.1 = private unnamed_addr constant [6 x i8] c"- Sub\00", align 1
@.str.2 = private unnamed_addr constant [6 x i8] c"- Mul\00", align 1
@.str.3 = private unnamed_addr constant [7 x i8] c"- FAdd\00", align 1
@.str.4 = private unnamed_addr constant [7 x i8] c"- FSub\00", align 1
@.str.5 = private unnamed_addr constant [7 x i8] c"- FMul\00", align 1
@.str.6 = private unnamed_addr constant [8 x i8] c"SUCCESS\00", align 1
@.str.7 = private unnamed_addr constant [5 x i8] c"FAIL\00", align 1

; Function Attrs: mustprogress noinline optnone sspstrong uwtable
define dso_local void @Start() #0 {
  %1 = alloca i32, align 4
  %2 = alloca float, align 4
  store i32 2, ptr %1, align 4
  %3 = load i32, ptr %1, align 4
  %4 = add nsw i32 %3, 2
  call void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef @.str, i32 noundef %4, i32 noundef 4)
  %5 = load i32, ptr %1, align 4
  %6 = sub nsw i32 %5, 4
  call void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef @.str.1, i32 noundef %6, i32 noundef -2)
  %7 = load i32, ptr %1, align 4
  %8 = mul nsw i32 %7, 5
  call void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef @.str.2, i32 noundef %8, i32 noundef 10)
  store float 1.500000e+00, ptr %2, align 4
  %9 = load float, ptr %2, align 4
  %10 = fadd float %9, 1.000000e+00
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.3, float noundef %10, float noundef 2.500000e+00)
  %11 = load float, ptr %2, align 4
  %12 = fsub float %11, 5.000000e-01
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.4, float noundef %12, float noundef 1.000000e+00)
  %13 = load float, ptr %2, align 4
  %14 = fmul float %13, 1.000000e+01
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.5, float noundef %14, float noundef 1.500000e+01)
  ret void
}

; Function Attrs: mustprogress noinline optnone sspstrong uwtable
define linkonce_odr dso_local void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 comdat {
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store i32 %1, ptr %5, align 4
  store i32 %2, ptr %6, align 4
  %7 = load i32, ptr %5, align 4
  %8 = load i32, ptr %6, align 4
  %9 = icmp eq i32 %7, %8
  br i1 %9, label %10, label %12

10:                                               ; preds = %3
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef @.str.6)
  %11 = load ptr, ptr %4, align 8
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %11)
  br label %16

12:                                               ; preds = %3
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef @.str.7)
  %13 = load ptr, ptr %4, align 8
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %13)
  %14 = load i32, ptr %5, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(i32 noundef %14)
  %15 = load i32, ptr %6, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(i32 noundef %15)
  br label %16

16:                                               ; preds = %12, %10
  ret void
}

; Function Attrs: mustprogress noinline optnone sspstrong uwtable
define linkonce_odr dso_local void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef %0, float noundef %1, float noundef %2) #0 comdat {
  %4 = alloca ptr, align 8
  %5 = alloca float, align 4
  %6 = alloca float, align 4
  store ptr %0, ptr %4, align 8
  store float %1, ptr %5, align 4
  store float %2, ptr %6, align 4
  %7 = load float, ptr %5, align 4
  %8 = load float, ptr %6, align 4
  %9 = fcmp oeq float %7, %8
  br i1 %9, label %10, label %12

10:                                               ; preds = %3
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef @.str.6)
  %11 = load ptr, ptr %4, align 8
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %11)
  br label %16

12:                                               ; preds = %3
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef @.str.7)
  %13 = load ptr, ptr %4, align 8
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %13)
  %14 = load float, ptr %5, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %14)
  %15 = load float, ptr %6, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %15)
  br label %16

16:                                               ; preds = %12, %10
  ret void
}

declare void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef) #1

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
