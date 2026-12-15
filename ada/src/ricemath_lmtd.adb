with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;
with Ricemath_Correction;

package body Ricemath_Lmtd is
   package Math is new Ricemath_Floats (Real);
   package Shared is new Ricemath_Crossflow_Mixed (Real, Types);
   package Correction is new Ricemath_Correction (Real, Types);
   use Math;
   use Types;
   use Ricemath_Ht_Hx;
   use Shared;
   function No (Reason : String) return Result
   is (Failure (No_Value_Error (Reason)));
   function Log_Mean (A, B : Real) return Result;
   function Log_Mean (A, B : Real) return Result is
      Lo : constant Real := Minimum (A, B);
      Hi : constant Real := Maximum (A, B);
      R  : Real;
   begin
      if Hi = Lo then
         return Value (Hi);
      end if;
      R := Hi / Lo;
      return
        Value
          ((if R <= 2.0
            then (Hi - Lo) / Ln_1p ((Hi - Lo) / Lo)
            elsif Is_Finite (R)
            then (Hi - Lo) / Ln (R)
            else (Hi - Lo) / (Ln (Hi) - Ln (Lo))));
   end Log_Mean;
   function Log_Mean_Temperature_Difference (Dt_A, Dt_B : Real) return Result
   is
   begin
      if not Is_Finite (Dt_A) or else Dt_A <= 0.0 then
         return
           Failure (Invalid ("dt_a", "must be finite and greater than 0"));
      elsif not Is_Finite (Dt_B) or else Dt_B <= 0.0 then
         return
           Failure (Invalid ("dt_b", "must be finite and greater than 0"));
      end if;
      return Log_Mean (Dt_A, Dt_B);
   end Log_Mean_Temperature_Difference;
   function Check_Temperatures (Thi, Tho, Tci, Tco : Real) return Result;
   function Check_Temperatures (Thi, Tho, Tci, Tco : Real) return Result is
   begin
      if not Is_Finite (Thi) then
         return Failure (Invalid ("t_hot_in", "must be finite"));
      elsif not Is_Finite (Tho) then
         return Failure (Invalid ("t_hot_out", "must be finite"));
      elsif not Is_Finite (Tci) then
         return Failure (Invalid ("t_cold_in", "must be finite"));
      elsif not Is_Finite (Tco) then
         return Failure (Invalid ("t_cold_out", "must be finite"));
      end if;
      return Success (0.0);
   end Check_Temperatures;
   function End_Mean
     (Thi, Tho, Tci, Tco : Real; Parallel : Boolean) return Result;
   function End_Mean
     (Thi, Tho, Tci, Tco : Real; Parallel : Boolean) return Result
   is
      Check : constant Result := Check_Temperatures (Thi, Tho, Tci, Tco);
      A, B  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      A := (if Parallel then Thi - Tci else Thi - Tco);
      B := (if Parallel then Tho - Tco else Tho - Tci);
      if not Is_Finite (A)
        or else A <= 0.0
        or else not Is_Finite (B)
        or else B <= 0.0
      then
         return
           No
             ("end temperature differences must be finite and greater than zero");
      end if;
      return Log_Mean (A, B);
   end End_Mean;
   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result
   is (End_Mean (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, False));
   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result
   is (End_Mean (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, True));
   function P_And_R
     (T_In, T_Out, T_Other_In, T_Other_Out : Real) return Pr_Result
   is
      Change, Inlet_Difference, Other_Change, P, R : Real;
   begin
      if not Is_Finite (T_In) then
         return (False, Invalid ("t_in", "must be finite"));
      elsif not Is_Finite (T_Out) then
         return (False, Invalid ("t_out", "must be finite"));
      elsif not Is_Finite (T_Other_In) then
         return (False, Invalid ("t_other_in", "must be finite"));
      elsif not Is_Finite (T_Other_Out) then
         return (False, Invalid ("t_other_out", "must be finite"));
      end if;
      Change := T_Out - T_In;
      Inlet_Difference := T_Other_In - T_In;
      Other_Change := T_Other_In - T_Other_Out;
      P := Change / Inlet_Difference;
      R := Other_Change / Change;
      if not Is_Finite (Change)
        or else not Is_Finite (Inlet_Difference)
        or else not Is_Finite (Other_Change)
        or else not Is_Finite (P)
        or else not Is_Finite (R)
        or else P < 0.0
        or else P > 1.0
        or else R < 0.0
      then
         return
           (False,
            No_Value_Error
              ("temperature ratios must be finite, P in [0, 1] and R nonnegative"));
      end if;
      return (True, P, R);
   end P_And_R;
   function Mean_Or_Ua
     (A : Arrangement; Thi, Tho, Tci, Tco, Duty : Real; Ua : Boolean)
      return Result;
   function Mean_Or_Ua
     (A : Arrangement; Thi, Tho, Tci, Tco, Duty : Real; Ua : Boolean)
      return Result
   is
      Check   : constant Result := Check_Temperatures (Thi, Tho, Tci, Tco);
      PR      : Pr_Result;
      F, Mean : Result;
   begin
      if not Check.Ok then
         return Check;
      elsif Ua and then (not Is_Finite (Duty) or else Duty < 0.0) then
         return Failure (Invalid ("duty", "must be finite and at least 0"));
      end if;
      PR := P_And_R (Tci, Tco, Thi, Tho);
      if not PR.Ok then
         return Types.Failure (PR.Failure);
      end if;
      F := Correction.Correction_Factor (A, PR.P, PR.R);
      if not F.Ok then
         return F;
      end if;
      Mean := Counterflow_Lmtd (Thi, Tho, Tci, Tco);
      if not Mean.Ok then
         return Mean;
      end if;
      Mean := Value (F.Value * Mean.Value);
      return
        (if not Mean.Ok or else not Ua
         then Mean
         else Value (Duty / Mean.Value));
   end Mean_Or_Ua;
   function Mean_Temperature_Difference
     (A : Arrangement; T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real)
      return Result
   is (Mean_Or_Ua (A, T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, 0.0, False));
   function Ua_From_Temperatures
     (A : Arrangement; T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Duty : Real)
      return Result
   is (Mean_Or_Ua (A, T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Duty, True));
end Ricemath_Lmtd;
