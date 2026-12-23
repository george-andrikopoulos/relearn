// fails-with: orderAgreesWithEquals
import controls.EqualityLaws;
import java.math.BigDecimal; import net.jqwik.api.*;
class PriceTest implements EqualityLaws<BigDecimal> { public Arbitrary<BigDecimal> values() { return Arbitraries.of(new BigDecimal("1.0"), new BigDecimal("1.00"), new BigDecimal("2")); } }
