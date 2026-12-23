// jvm: -XX:+UseParallelGC -XX:+UnlockDiagnosticVMOptions -XX:+DebugNonSafepoints
import controls.ProfilerCalibration;
final class Main { public static void main(String[] a) throws Exception { ProfilerCalibration.check(ProfilerCalibration::byJfr); } }
