// jvm: -Xms64m -Xmx64m -XX:+AlwaysPreTouch
import controls.HotJvm;
final class Main { public static void main(String[] a) { HotJvm.require(HotJvm.RESIDENT); } }
