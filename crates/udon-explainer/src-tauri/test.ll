; ModuleID = '../../../test.cpp'
source_filename = "../../../test.cpp"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

$_ZN9PhazeUdon6TestEqIiEEvPcT_S2_ = comdat any

$_ZN9PhazeUdon6TestEqIfEEvPcT_S2_ = comdat any

@.str = private unnamed_addr constant [6 x i8] c"- Add\00", align 1
@.str.1 = private unnamed_addr constant [6 x i8] c"- Sub\00", align 1
@.str.2 = private unnamed_addr constant [6 x i8] c"- Mul\00", align 1
@.str.3 = private unnamed_addr constant [7 x i8] c"- SDiv\00", align 1
@.str.4 = private unnamed_addr constant [7 x i8] c"- SRem\00", align 1
@.str.5 = private unnamed_addr constant [7 x i8] c"- FAdd\00", align 1
@.str.6 = private unnamed_addr constant [7 x i8] c"- FSub\00", align 1
@.str.7 = private unnamed_addr constant [7 x i8] c"- FMul\00", align 1
@.str.8 = private unnamed_addr constant [7 x i8] c"- FDiv\00", align 1
@.str.9 = private unnamed_addr constant [9 x i8] c"SUCCESS \00", align 1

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
  %9 = load i32, ptr %1, align 4
  %10 = sdiv i32 20, %9
  call void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef @.str.3, i32 noundef %10, i32 noundef 10)
  %11 = load i32, ptr %1, align 4
  %12 = srem i32 11, %11
  call void @_ZN9PhazeUdon6TestEqIiEEvPcT_S2_(ptr noundef @.str.4, i32 noundef %12, i32 noundef 1)
  store float 1.500000e+00, ptr %2, align 4
  %13 = load float, ptr %2, align 4
  %14 = fadd float %13, 1.000000e+00
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.5, float noundef %14, float noundef 2.500000e+00)
  %15 = load float, ptr %2, align 4
  %16 = fsub float %15, 5.000000e-01
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.6, float noundef %16, float noundef 1.000000e+00)
  %17 = load float, ptr %2, align 4
  %18 = fmul float %17, 1.000000e+01
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.7, float noundef %18, float noundef 1.500000e+01)
  %19 = load float, ptr %2, align 4
  %20 = fdiv float 1.500000e+01, %19
  call void @_ZN9PhazeUdon6TestEqIfEEvPcT_S2_(ptr noundef @.str.8, float noundef %20, float noundef 1.000000e+01)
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
  br i1 %9, label %10, label %13

10:                                               ; preds = %3
  %11 = load ptr, ptr %4, align 8
  %12 = call noundef ptr @"EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString"(ptr noundef @.str.9, ptr noundef %11)
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %12)
  br label %18

13:                                               ; preds = %3
  %14 = load ptr, ptr %4, align 8
  %15 = call noundef ptr @"EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString"(ptr noundef @.str.9, ptr noundef %14)
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %15)
  %16 = load i32, ptr %5, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(i32 noundef %16)
  %17 = load i32, ptr %6, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(i32 noundef %17)
  br label %18

18:                                               ; preds = %13, %10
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
  br i1 %9, label %10, label %13

10:                                               ; preds = %3
  %11 = load ptr, ptr %4, align 8
  %12 = call noundef ptr @"EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString"(ptr noundef @.str.9, ptr noundef %11)
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %12)
  br label %18

13:                                               ; preds = %3
  %14 = load ptr, ptr %4, align 8
  %15 = call noundef ptr @"EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString"(ptr noundef @.str.9, ptr noundef %14)
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef %15)
  %16 = load float, ptr %5, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %16)
  %17 = load float, ptr %6, align 4
  call void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(float noundef %17)
  br label %18

18:                                               ; preds = %13, %10
  ret void
}

declare void @"EXTERN:UnityEngineDebug.__Log__SystemObject__SystemVoid"(ptr noundef) #1

declare noundef ptr @"EXTERN:SystemString.__op_Addition__SystemString_SystemString__SystemString"(ptr noundef, ptr noundef) #1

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
