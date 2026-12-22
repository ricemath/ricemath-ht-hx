// Copyright (c) 2026 Kevin J. Rice
import com.ricemath.hthx.Arrangement;
import com.ricemath.hthx.HtHxException;
import com.ricemath.hthx.Hthx;
import com.ricemath.hthx.Rating;

public final class Example {
    private Example() {}

    public static void main(String[] arguments) {
        double effectiveness = Hthx.counterflowEffectiveness(1.0, 1.0);
        System.out.printf("Effectiveness: %.6f%n", effectiveness);
        Rating rating = Hthx.rate(Arrangement.COUNTERFLOW, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
        System.out.printf("Duty: %.3f%n", rating.duty());
        System.out.printf("Hot outlet: %.3f%n", rating.tHotOut());
        try {
            Hthx.counterflowEffectiveness(-1.0, 1.0);
        } catch (HtHxException error) {
            System.out.println(error.getMessage());
        }
    }
}
