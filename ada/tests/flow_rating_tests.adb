with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Support;
with Ricemath_Ht_Hx;
with Ricemath_Flow;
with Ricemath_Rating;
package body Flow_Rating_Tests is
   --  Replay and properties use the caller's floating precision.
   generic type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package T is new Ricemath_Ht_Hx.Real_Types (Real);
      package F is new Fixture_Support (Real, T);
      package Flow is new Ricemath_Flow (Real, T);
      package Rating is new Ricemath_Rating (Real, T);
      use Ricemath_Ht_Hx; use Flow; use Rating;
      Current : Natural := 0;
      function Arrangement_Of (Variant : String) return Arrangement is
         Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
         V : constant String := Variant (Variant'First ..
           (if Slash = 0 then Variant'Last else Slash - 1));
      begin
         if V = "shell_tube_1" then return (Shell_Tube, 1);
         elsif V = "shell_tube_2" then return (Shell_Tube, 2);
         elsif V = "shell_tube_0" then return (Shell_Tube, 0);
         else
            case Arrangement_Kind'Value (V) is
               when Counterflow => return (Kind => Counterflow);
               when Parallel_Flow => return (Kind => Parallel_Flow);
               when Crossflow_Unmixed => return (Kind => Crossflow_Unmixed);
               when Crossflow_Cmax_Mixed => return (Kind => Crossflow_Cmax_Mixed);
               when Crossflow_Cmin_Mixed => return (Kind => Crossflow_Cmin_Mixed);
               when Crossflow_Both_Mixed => return (Kind => Crossflow_Both_Mixed);
               when Shell_Tube => return (Shell_Tube, 1);
            end case;
         end if;
      end Arrangement_Of;
      function Evaluate (Variant : String; A : F.Real_Array) return T.Result is
         R : Rating_Result;
      begin
         case Current is
            when 0 => return Counterflow_Effectiveness (A (1), A (2));
            when 1 => return Parallel_Flow_Effectiveness (A (1), A (2));
            when 2 => return Phase_Change_Effectiveness (A (1));
            when 3 => return Effectiveness (Arrangement_Of (Variant), A (1), A (2));
            when others =>
               R := Rate (Arrangement_Of (Variant), A (1), A (2), A (3), A (4), A (5));
               if not R.Ok then return T.Failure (R.Failure); end if;
               if Ada.Strings.Fixed.Index (Variant, "/duty") > 0 then
                  return T.Success (R.Value.Duty);
               elsif Ada.Strings.Fixed.Index (Variant, "/t_hot_out") > 0 then
                  return T.Success (R.Value.T_Hot_Out);
               else return T.Success (R.Value.T_Cold_Out); end if;
         end case;
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      Data : constant F.Table := F.Read ("../tests/fixtures/values" &
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      Report : F.Report;
      Counts : constant array (0 .. 4) of Natural := [151, 151, 19, 105, 236];
      Errors : constant array (0 .. 4) of Natural := [7, 7, 3, 9, 20];
      function Got (R : T.Result) return Real is
      begin
         Assert (R.Ok, "expected flow value"); return R.Value;
      end Got;
      procedure Close (X, Y : Real) is
      begin
         Assert (abs (X - Y) <= 128.0 * Real'Model_Epsilon * abs Y, "property");
      end Close;
      type Reals is array (Positive range <>) of Real;
      procedure Bad (R : Rating_Result; Name : String := "") is
      begin
         Assert (not R.Ok, "expected rating error");
         Assert ((if Name = "" then R.Failure.Kind = No_Value else
           R.Failure.Kind = Invalid_Input and then Image (R.Failure.Name) = Name), "error order");
      end Bad;
      procedure Flow_Properties is
         package WT is new Ricemath_Ht_Hx.Real_Types (Long_Float);
         package WF is new Ricemath_Flow (Long_Float, WT);
         A, B : Real;
         X : T.Result;
         Y : WT.Result;
      begin
         for C of Reals'[0.0, 0.25, 0.75, 1.0] loop
            for N of Reals'[0.0, 0.01, 0.5, 2.0, 9.0] loop
               for I in 0 .. 2 loop
                  X := (case I is
                    when 0 => Counterflow_Effectiveness (N, C),
                    when 1 => Parallel_Flow_Effectiveness (N, C),
                    when others => Phase_Change_Effectiveness (N));
                  A := Got (X);
                  Y := (case I is
                    when 0 => WF.Counterflow_Effectiveness (Long_Float (N), Long_Float (C)),
                    when 1 => WF.Parallel_Flow_Effectiveness (Long_Float (N), Long_Float (C)),
                    when others => WF.Phase_Change_Effectiveness (Long_Float (N)));
                  Assert (Y.Ok, "wide result");
                  B := Real (Y.Value);
                  Assert (abs (A - B) <= 16.0 * Real'Model_Epsilon * B, "precision agreement");
               end loop;
               A := Got (Counterflow_Effectiveness (N, 1.0));
               B := Got (Counterflow_Effectiveness (N, Real (1.0 - 1.0e-9)));
               Assert (abs (A - B) <= Real (1.0e-8) * A, "continuity");
            end loop;
            Assert (abs (Got (Counterflow_Effectiveness (1.0e-9, C)) - 1.0e-9) <=
              Real'Max (4.0e-18, 16.0 * Real'Model_Epsilon * 1.0e-9), "small cf");
            Assert (abs (Got (Parallel_Flow_Effectiveness (1.0e-9, C)) - 1.0e-9) <=
              Real'Max (4.0e-18, 16.0 * Real'Model_Epsilon * 1.0e-9), "small pf");
         end loop;
      end Flow_Properties;
      procedure Limits is
         Nan : constant Real := F.Number ("nan");
         A : constant Arrangement := (Shell_Tube, 0);
      begin
         Bad (Rate (A, Nan, Nan, 0.0, 0.0, -1.0), "t_hot_in");
         Bad (Rate (A, 100.0, Nan, 0.0, 0.0, -1.0), "t_cold_in");
         Bad (Rate (A, 100.0, 101.0, 0.0, 0.0, -1.0), "t_cold_in");
         Bad (Rate (A, 100.0, 20.0, 0.0, 0.0, -1.0), "c_hot");
         Bad (Rate (A, 100.0, 20.0, 1.0, 0.0, -1.0), "c_cold");
         Bad (Rate (A, 100.0, 20.0, 1.0, 1.0, -1.0), "ua");
         Bad (Rate (A, 100.0, 20.0, 1.0, 1.0, 1.0), "shell_passes");
         Bad (Rate ((Kind => Counterflow), 100.0, 20.0,
           Real'Model_Small, 1.0, Real'Last), "ntu");
         Bad (Rate ((Kind => Counterflow), Real'Last, -Real'Last, 1.0, 1.0, 1.0));
         Bad (Rate ((Kind => Counterflow), Real'Last, 0.0, 4.0, 4.0, 4.0));
         Bad (Rate ((Kind => Crossflow_Unmixed), 100.0, 20.0, 1.0, 1.0, 1.0e6 + 1.0), "ntu");
         Assert (Got (Counterflow_Effectiveness (Real'Last, 0.5)) = 1.0, "large cf");
         Assert (Got (Counterflow_Effectiveness (Real'Last, 1.0)) = 1.0, "large equal");
         Close (Got (Parallel_Flow_Effectiveness (Real'Last, 1.0)), 0.5);
      end Limits;
      procedure Run is
         R, Zero, Equal, Swapped : Rating_Result;
         E, P : Real;
      begin
      Limits; Flow_Properties;
      for I in Counts'Range loop
         Current := I;
         Replay (Data, (case I is
           when 0 => "counterflow_effectiveness", when 1 => "parallel_flow_effectiveness",
           when 2 => "phase_change_effectiveness", when 3 => "effectiveness",
           when others => "rate"), Report);
         Assert (Report.Rows = Counts (I) and Report.Error_Rows = Errors (I), "all rows");
      end loop;
      for C of Reals'[0.0, 0.1, 0.5, 0.9, Real (1.0 - 2.0**(-20)), 1.0] loop
         for N of Reals'[0.0, 1.0e-9, 1.0e-6, 0.1, 0.7, 1.0, 3.0, 12.0, 60.0] loop
            E := Got (Counterflow_Effectiveness (N, C));
            P := Got (Parallel_Flow_Effectiveness (N, C));
            Assert (E >= 0.0 and E <= 1.0 and P <= E * (1.0 + 4.0 * Real'Model_Epsilon), "bounds");
            Assert (P <= (1.0 / (1.0 + C)) * (1.0 + 4.0 * Real'Model_Epsilon), "parallel limit");
            Close (Got (Counterflow_Effectiveness (N, 1.0)), N / (1.0 + N));
            Assert (Got (Counterflow_Effectiveness (N, 0.0)) = Got (Phase_Change_Effectiveness (N)), "cr zero");
         end loop;
      end loop;
      for Kind in Arrangement_Kind loop
         for Ch of Reals'[1.0, 2.0] loop
            declare A : constant Arrangement := Arrangement_Of
              ((if Kind = Shell_Tube then "shell_tube_2" else Kind'Image)); begin
               R := Rate (A, 100.0, 20.0, Ch, 3.0, 4.0);
               Zero := Rate (A, 100.0, 20.0, Ch, 3.0, 0.0);
               Equal := Rate (A, 100.0, 100.0, Ch, 3.0, 4.0);
               Swapped := Rate (A, 100.0, 20.0, 3.0, Ch, 4.0);
               Assert (R.Ok and Zero.Ok and Equal.Ok and Swapped.Ok, "ratings");
               Close (Ch * (100.0 - R.Value.T_Hot_Out), R.Value.Duty);
               Close (3.0 * (R.Value.T_Cold_Out - 20.0), R.Value.Duty);
               Close (Swapped.Value.Duty, R.Value.Duty);
               Close (100.0 - Swapped.Value.T_Hot_Out, R.Value.T_Cold_Out - 20.0);
               Assert (R.Value.T_Hot_Out in 20.0 .. 100.0 and R.Value.T_Cold_Out in 20.0 .. 100.0, "outlets");
               Assert (Zero.Value.Duty = 0.0 and Zero.Value.T_Hot_Out = 100.0 and
                 Zero.Value.T_Cold_Out = 20.0 and Equal.Value.Duty = 0.0 and
                 Equal.Value.T_Hot_Out = 100.0 and Equal.Value.T_Cold_Out = 100.0, "zero and equal");
            end;
         end loop;
      end loop;
      end Run;
   end Checks;
   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);
   procedure Run is
   begin
      Small.Run; Wide.Run;
   end Run;
end Flow_Rating_Tests;
