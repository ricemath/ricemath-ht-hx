with Ricemath_Floats;
with Ricemath_Flow;
with Ricemath_Shell_Tube;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Crossflow_Mixed;

package body Ricemath_Rating is
   use Ricemath_Ht_Hx;
   package Math is new Ricemath_Floats (Real);
   package Flow is new Ricemath_Flow (Real, Types);
   package Shell is new Ricemath_Shell_Tube (Real, Types);
   package Unmixed is new Ricemath_Crossflow_Unmixed (Real, Types);
   package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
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
end Ricemath_Rating;
