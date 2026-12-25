with Ricemath_Floats;
with Ricemath_Flow;
with Ricemath_Shell_Tube;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Crossflow_Mixed;
with Ricemath_Flow_Inverse;
with Ricemath_Crossflow_Inverse;

package body Ricemath_Rating is
   use Ricemath_Ht_Hx;
   package Math is new Ricemath_Floats (Real);
   package Flow is new Ricemath_Flow (Real, Types);
   package Shell is new Ricemath_Shell_Tube (Real, Types);
   package Unmixed is new Ricemath_Crossflow_Unmixed (Real, Types);
   package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
   package Inverse is new Ricemath_Flow_Inverse (Real, Types);
   package Unmixed_Inverse is new Ricemath_Crossflow_Inverse (Real, Types);
   function Effectiveness
     (Layout : Arrangement; Ntu, Cr : Real) return Types.Result is
   begin
      case Layout.Kind is
         when Counterflow          =>
            return Flow.Counterflow_Effectiveness (Ntu, Cr);

         when Parallel_Flow        =>
            return Flow.Parallel_Flow_Effectiveness (Ntu, Cr);

         when Shell_Tube           =>
            return
              Shell.Shell_Tube_Effectiveness
                (Ntu, Cr, Shell.Count (Layout.Shell_Passes));

         when Crossflow_Unmixed    =>
            return Unmixed.Crossflow_Unmixed_Effectiveness (Ntu, Cr);

         when Crossflow_Cmax_Mixed =>
            return Mixed.Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr);

         when Crossflow_Cmin_Mixed =>
            return Mixed.Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr);

         when Crossflow_Both_Mixed =>
            return Mixed.Crossflow_Both_Mixed_Effectiveness (Ntu, Cr);
      end case;
   end Effectiveness;
   function Rate
     (Layout : Arrangement; T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua : Real)
      return Rating_Result
   is
      function Bad (Name, Reason : String) return Rating_Result
      is (Ok => False, Failure => Invalid (Name, Reason));
      Cmin, Cmax, Dt  : Real;
      E, Q, Hot, Cold : Types.Result;
   begin
      if not Math.Is_Finite (T_Hot_In) then
         return Bad ("t_hot_in", "must be finite");
      elsif not Math.Is_Finite (T_Cold_In) then
         return Bad ("t_cold_in", "must be finite");
      elsif T_Cold_In > T_Hot_In then
         return Bad ("t_cold_in", "must be at most t_hot_in");
      elsif not Math.Is_Finite (C_Hot) or else C_Hot <= 0.0 then
         return Bad ("c_hot", "must be finite and greater than 0");
      elsif not Math.Is_Finite (C_Cold) or else C_Cold <= 0.0 then
         return Bad ("c_cold", "must be finite and greater than 0");
      elsif not Math.Is_Finite (Ua) or else Ua < 0.0 then
         return Bad ("ua", "must be finite and at least 0");
      end if;
      Cmin := Math.Minimum (C_Hot, C_Cold);
      Cmax := Math.Maximum (C_Hot, C_Cold);
      E := Effectiveness (Layout, Ua / Cmin, Cmin / Cmax);
      if not E.Ok then
         return (Ok => False, Failure => E.Failure);
      end if;
      Dt := T_Hot_In - T_Cold_In;
      Q := Mixed.Value ((E.Value * Cmin) * Dt);
      if not Q.Ok then
         return (Ok => False, Failure => Q.Failure);
      end if;
      Hot := Mixed.Value (T_Hot_In - (E.Value * (Cmin / C_Hot)) * Dt);
      if not Hot.Ok then
         return (Ok => False, Failure => Hot.Failure);
      end if;
      Cold := Mixed.Value (T_Cold_In + (E.Value * (Cmin / C_Cold)) * Dt);
      if not Cold.Ok then
         return (Ok => False, Failure => Cold.Failure);
      end if;
      return (Ok => True, Value => (Q.Value, Hot.Value, Cold.Value));
   end Rate;
   function Ntu
     (Layout : Arrangement; Effectiveness, Cr : Real) return Types.Result is
   begin
      case Layout.Kind is
         when Counterflow          =>
            return Inverse.Counterflow_Ntu (Effectiveness, Cr);

         when Parallel_Flow        =>
            return Inverse.Parallel_Flow_Ntu (Effectiveness, Cr);

         when Shell_Tube           =>
            return
              Shell.Shell_Tube_Ntu
                (Effectiveness, Cr, Shell.Count (Layout.Shell_Passes));

         when Crossflow_Unmixed    =>
            return Unmixed_Inverse.Crossflow_Unmixed_Ntu (Effectiveness, Cr);

         when Crossflow_Cmax_Mixed =>
            return Mixed.Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr);

         when Crossflow_Cmin_Mixed =>
            return Mixed.Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr);

         when Crossflow_Both_Mixed =>
            return
              Types.Failure
                (Invalid
                   ("arrangement",
                    "no inverse for crossflow with both fluids mixed"));
      end case;
   end Ntu;
   function Size_Ua
     (Layout                                   : Arrangement;
      T_Hot_In, T_Cold_In, C_Hot, C_Cold, Duty : Real) return Types.Result
   is
      function Bad (Name, Reason : String) return Types.Result
      is (Types.Failure (Invalid (Name, Reason)));
      Cmin, Cmax, Dt : Real;
      Eps, Units     : Types.Result;
   begin
      if not Math.Is_Finite (T_Hot_In) then
         return Bad ("t_hot_in", "must be finite");
      elsif not Math.Is_Finite (T_Cold_In) then
         return Bad ("t_cold_in", "must be finite");
      elsif T_Cold_In > T_Hot_In then
         return Bad ("t_cold_in", "must be at most t_hot_in");
      elsif not Math.Is_Finite (C_Hot) or else C_Hot <= 0.0 then
         return Bad ("c_hot", "must be finite and greater than 0");
      elsif not Math.Is_Finite (C_Cold) or else C_Cold <= 0.0 then
         return Bad ("c_cold", "must be finite and greater than 0");
      elsif not Math.Is_Finite (Duty) or else Duty < 0.0 then
         return Bad ("duty", "must be finite and at least 0");
      end if;
      Cmin := Math.Minimum (C_Hot, C_Cold);
      Cmax := Math.Maximum (C_Hot, C_Cold);
      Dt := T_Hot_In - T_Cold_In;
      if Dt = 0.0 then
         if Duty = 0.0 then
            return Types.Success (0.0);
         end if;
         return
           Types.Failure
             (No_Value_Error ("equal inlet temperatures need a zero duty"));
      end if;
      Eps := Mixed.Value (Duty / (Cmin * Dt));
      if not Eps.Ok then
         return Eps;
      end if;
      Units := Ntu (Layout, Eps.Value, Cmin / Cmax);
      if not Units.Ok then
         return Units;
      end if;
      return Mixed.Value (Units.Value * Cmin);
   end Size_Ua;
   function Phi (S : Real) return Real
   is (if S = 0.0 then 1.0 else -Math.Exp_M1 (-S) / S);
   function Pair (A, B : Real) return Pair_Result;
   function Pair (A, B : Real) return Pair_Result is
      X : constant Types.Result := Mixed.Value (A);
      Y : constant Types.Result := Mixed.Value (B);
   begin
      if not X.Ok then
         return (Ok => False, Failure => X.Failure);
      elsif not Y.Ok then
         return (Ok => False, Failure => Y.Failure);
      end if;
      return (Ok => True, T_Hot => A, T_Cold => B);
   end Pair;
   function Bad_Z (Z : Real) return Boolean
   is (not Math.Is_Finite (Z) or else Z < 0.0 or else Z > 1.0);
   function Z_Error (Z : Real) return Pair_Result
   is (if not Math.Is_Finite (Z)
       then (Ok => False, Failure => Invalid ("z", "must be finite"))
       else (Ok => False, Failure => Invalid ("z", "must be in [0, 1]")));
   function Counterflow_Temperatures_At
     (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z : Real) return Pair_Result
   is
      R    : constant Rating_Result :=
        Rate ((Kind => Counterflow), T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua);
      A, Q : Real;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif Bad_Z (Z) then
         return Z_Error (Z);
      end if;
      A := Ua * (1.0 / C_Hot - 1.0 / C_Cold);
      if A >= 0.0 then
         Q := (T_Hot_In - R.Value.T_Cold_Out) * Ua * Z * Phi (A * Z);
         return Pair (T_Hot_In - Q / C_Hot, R.Value.T_Cold_Out - Q / C_Cold);
      end if;
      declare
         W : constant Real := 1.0 - Z;
      begin
         Q := (R.Value.T_Hot_Out - T_Cold_In) * Ua * W * Phi (-A * W);
         return Pair (R.Value.T_Hot_Out + Q / C_Hot, T_Cold_In + Q / C_Cold);
      end;
   end Counterflow_Temperatures_At;
   function Parallel_Flow_Temperatures_At
     (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z : Real) return Pair_Result
   is
      R : constant Rating_Result :=
        Rate
          ((Kind => Parallel_Flow), T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua);
      B : Real;
      Q : Real;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif Bad_Z (Z) then
         return Z_Error (Z);
      end if;
      B := Ua * (1.0 / C_Hot + 1.0 / C_Cold);
      Q := (T_Hot_In - T_Cold_In) * Ua * Z * Phi (B * Z);
      return Pair (T_Hot_In - Q / C_Hot, T_Cold_In + Q / C_Cold);
   end Parallel_Flow_Temperatures_At;
end Ricemath_Rating;
