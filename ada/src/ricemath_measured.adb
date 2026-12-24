with Ricemath_Floats;

package body Ricemath_Measured is
   package Math is new Ricemath_Floats (Real);

   function Value (R : Measured_Result) return Real is
   begin
      if R.Note = Unavailable then
         raise Unavailable_Output with Ricemath_Ht_Hx.Image (R.Note_Text);
      end if;
      return R.Raw_Value;
   end Value;

   function Image (R : Measured_Result) return String
   is (Ricemath_Ht_Hx.Image (R.Note_Text));

   function Make
     (Value, Std_Dev : Real;
      Grad           : Gradient;
      Note           : Note_Kind := None;
      Text           : String := "") return Measured_Result
   is (Ok        => True,
       Raw_Value => Value,
       Std_Dev   => Std_Dev,
       Grad      => Grad,
       Note      => Note,
       Note_Text => Ricemath_Ht_Hx.To_Text (Text));

   function Unavailable (Reason : String) return Measured_Result
   is (Make (Real'Last, Real'Last, [others => 0.0], Unavailable, Reason));

   function Identity (N : Positive) return Correlation is
      R : Correlation (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         R (I, I) := 1.0;
      end loop;
      return R;
   end Identity;

   function Combined
     (G : Gradient; U : Gradient; N : Positive; Corr : Correlation) return Real
   is
      Sum : Real := 0.0;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            Sum :=
              Sum
              + G (I)
                * G (J)
                * U (I)
                * U (J)
                * Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1);
         end loop;
      end loop;
      return Math.Sqrt (Math.Maximum (Sum, 0.0));
   end Combined;

   function Bad_Std_Dev (U : Gradient; N : Positive) return Natural is
   begin
      for I in 1 .. N loop
         if not (U (I) >= 0.0 and then U (I) <= Real'Last) then
            return I;
         end if;
      end loop;
      return 0;
   end Bad_Std_Dev;
end Ricemath_Measured;
