// fails-with: the profiler named
// jvm: -XX:+UseParallelGC
import controls.ProfilerCalibration;
final class Main { public static void main(String[] a) throws Exception { ProfilerCalibration.check(ProfilerCalibration::byStackTrace); } }
