// fails-with: AlwaysPreTouch is false
// jvm: -Xms64m -Xmx64m
import controls.HotJvm;
final class Main { public static void main(String[] a) { HotJvm.require(HotJvm.RESIDENT); } }
