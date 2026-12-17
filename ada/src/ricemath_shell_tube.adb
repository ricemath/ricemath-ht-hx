with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;

package body Ricemath_Shell_Tube is
   package Math is new Ricemath_Floats (Real);
   package Shared is new Ricemath_Crossflow_Mixed (Real, Types);
   use Math, Shared, Types, Ricemath_Ht_Hx;
   function Check
     (A, Cr  : Real;
      N      : Count;
      Inv    : Boolean;
      Series : Boolean := False;
      Unit   : Boolean := False) return Result;
   function Combine (E, Cr, N : Real) return Real;
   function Recover (E, Cr, N : Real) return Real;
   function Parallel_Series
     (E, Cr : Real; Units : Count; Inv : Boolean) return Result;
   function Check
     (A, Cr  : Real;
      N      : Count;
      Inv    : Boolean;
      Series : Boolean := False;
      Unit   : Boolean := False) return Result
   is
      C : constant Result := Inputs (A, Cr, Inv);
   begin
      if not C.Ok then
         if Series
           and then Unit
           and then C.Failure.Kind = Invalid_Input
           and then Image (C.Failure.Name) = "effectiveness"
         then
            return
              Failure
                (Invalid ("unit_effectiveness", Image (C.Failure.Reason)));
         end if;
         return C;
      elsif N = 0 then
         return
           Failure
             (Invalid
                ((if Series then "units" else "shell_passes"),
                 "must be at least 1"));
      end if;
      return C;
   end Check;
   function Combine (E, Cr, N : Real) return Real is
      D : constant Real := 1.0 - Cr;
      W : constant Real := E / (1.0 - E);
      X : Real;
   begin
      if D = 0.0 then
         return (N * W) / (N * W + 1.0);
      end if;
      X := N * Ln_1p (W * D);
      --  Ada Exp raises on overflow. Rust allows infinity and then d/g is zero.
      if X > Ln (Real'Last) then
         return 1.0;
      end if;
      return 1.0 / (1.0 + D / Exp_M1 (X));
   end Combine;
   function Recover (E, Cr, N : Real) return Real is
      D : constant Real := 1.0 - Cr;
      H : Real;
   begin
      if D = 0.0 then
         return E / (N - (N - 1.0) * E);
      end if;
      H := Exp_M1 (Ln_1p (E * D / (1.0 - E)) / N);
      return H / (H + D);
   end Recover;
   function Shell_Tube_Effectiveness
     (Ntu, Cr : Real; Shell_Passes : Count) return Result
   is
      C           : constant Result := Check (Ntu, Cr, Shell_Passes, False);
      N, S, E, E1 : Real;
   begin
      if not C.Ok then
         return C;
      elsif Ntu = 0.0 then
         return Value (0.0);
      elsif Cr = 0.0 then
         return Value (-Exp_M1 (-Ntu));
      end if;
      N := Real (Long_Float (Shell_Passes));
      S := Sqrt (1.0 + Cr * Cr);
      E := Exp_M1 (-((Ntu / N) * S));
      E1 := (-2.0 * E) / (S * (2.0 + E) - (1.0 + Cr) * E);
      return Value ((if Shell_Passes = 1 then E1 else Combine (E1, Cr, N)));
   end Shell_Tube_Effectiveness;
   function Shell_Tube_Ntu
     (Effectiveness, Cr : Real; Shell_Passes : Count) return Result
   is
      C                  : constant Result :=
        Check (Effectiveness, Cr, Shell_Passes, True);
      V                  : constant Real := Effectiveness;
      N, E1, S, Q, Limit : Real;
   begin
      if not C.Ok then
         return C;
      elsif V = 0.0 then
         return Value (0.0);
      elsif V = 1.0 then
         return Above_Largest;
      elsif Cr = 0.0 then
         return Value (-Ln_1p (-V));
      end if;
      N := Real (Long_Float (Shell_Passes));
      S := Sqrt (1.0 + Cr * Cr);
      E1 := 2.0 / (1.0 + Cr + S);
      Limit := (if Shell_Passes = 1 then E1 else Combine (E1, Cr, N));
      if V >= Limit then
         return Above_Largest;
      end if;
      E1 := (if Shell_Passes = 1 then V else Recover (V, Cr, N));
      Q := (2.0 / E1 - (1.0 + Cr)) / S;
      if Q <= 1.0 then
         return Above_Largest;
      end if;
      return Value (N * (Ln_1p (2.0 / (Q - 1.0)) / S));
   end Shell_Tube_Ntu;
   function Series_Counterflow_Effectiveness
     (Unit_Effectiveness, Cr : Real; Units : Count) return Result
   is
      C : constant Result :=
        Check (Unit_Effectiveness, Cr, Units, True, True, True);
   begin
      if not C.Ok then
         return C;
      elsif Units = 1 or Unit_Effectiveness = 0.0 or Unit_Effectiveness = 1.0
      then
         return Value (Unit_Effectiveness);
      end if;
      return
        Value (Combine (Unit_Effectiveness, Cr, Real (Long_Float (Units))));
   end Series_Counterflow_Effectiveness;
   function Series_Counterflow_Unit_Effectiveness
     (Effectiveness, Cr : Real; Units : Count) return Result
   is
      C : constant Result := Check (Effectiveness, Cr, Units, True, True);
   begin
      if not C.Ok then
         return C;
      elsif Units = 1 or Effectiveness = 0.0 or Effectiveness = 1.0 then
         return Value (Effectiveness);
      end if;
      return Value (Recover (Effectiveness, Cr, Real (Long_Float (Units))));
   end Series_Counterflow_Unit_Effectiveness;
   function Parallel_Series
     (E, Cr : Real; Units : Count; Inv : Boolean) return Result
   is
      C : constant Result := Check (E, Cr, Units, True, True, not Inv);
      S : Real;
      N : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      S := 1.0 + Cr;
      if E >= 1.0 / S then
         return Above_Largest;
      elsif Units = 1 or E = 0.0 then
         return Value (E);
      end if;
      N := Real (Long_Float (Units));
      return
        Value
          (-Exp_M1 ((if Inv then Ln_1p (-E * S) / N else Ln_1p (-E * S) * N))
           / S);
   end Parallel_Series;
   function Series_Parallel_Effectiveness
     (Unit_Effectiveness, Cr : Real; Units : Count) return Result
   is (Parallel_Series (Unit_Effectiveness, Cr, Units, False));
   function Series_Parallel_Unit_Effectiveness
     (Effectiveness, Cr : Real; Units : Count) return Result
   is (Parallel_Series (Effectiveness, Cr, Units, True));
end Ricemath_Shell_Tube;
