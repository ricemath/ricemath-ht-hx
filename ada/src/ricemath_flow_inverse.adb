with Ricemath_Floats;

package body Ricemath_Flow_Inverse
  with SPARK_Mode => Off
is
   --  Floating operations retain the Rust order.
   package Math is new Ricemath_Floats (Real);
   use Math;
   use Types;
   use Ricemath_Ht_Hx;
   function Inputs (E, Cr : Real) return Result;
   function Inputs (E, Cr : Real) return Result is
      Reason : constant String := "must be finite, at least 0 and at most 1";
   begin
      if not Is_Finite (E) or else E < 0.0 or else E > 1.0 then
         return Failure (Invalid ("effectiveness", Reason));
      elsif not Is_Finite (Cr) or else Cr < 0.0 or else Cr > 1.0 then
         return Failure (Invalid ("cr", Reason));
      end if;
      return Success (0.0);
   end Inputs;
   function Above return Result
   is (Failure
         (No_Value_Error
            ("the effectiveness is at or above the largest value of the arrangement")));
   function Value (X : Real) return Result
   is (if Is_Finite (X)
       then Success (X)
       else
         Failure
           (No_Value_Error ("the result is not a finite value of the type")));
   function Counterflow_Ntu (Effectiveness, Cr : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr);
      W, D  : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif Effectiveness = 1.0 then
         return Above;
      end if;
      W := Effectiveness / (1.0 - Effectiveness);
      D := 1.0 - Cr;
      return (if D = 0.0 then Value (W) else Value (Ln_1p (W * D) / D));
   end Counterflow_Ntu;
   function Parallel_Flow_Ntu (Effectiveness, Cr : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr);
      S, U  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      S := 1.0 + Cr;
      U := Effectiveness * S;
      return (if U >= 1.0 then Above else Value (-Ln_1p (-U) / S));
   end Parallel_Flow_Ntu;
   function Phase_Change_Ntu (Effectiveness : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, 0.0);
   begin
      return
        (if not Check.Ok
         then Check
         elsif Effectiveness = 1.0
         then Above
         else Value (-Ln_1p (-Effectiveness)));
   end Phase_Change_Ntu;
end Ricemath_Flow_Inverse;
