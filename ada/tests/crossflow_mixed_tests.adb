with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support;
with Ricemath_Floats;
with Ricemath_Ht_Hx;
with Ricemath_Crossflow_Mixed;
procedure Crossflow_Mixed_Tests with SPARK_Mode => Off is
   --  Tests replay oracle rows and check float properties in both precisions.
   generic
      type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package M is new Ricemath_Crossflow_Mixed (Real, Types);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      use M;
      type Function_Id is (Cmax_E, Cmin_E, Both_E, Cmax_N, Cmin_N);
      Current : Function_Id := Cmax_E;
      function Evaluate (Variant : String; Args : F.Real_Array) return Types.Result is
         pragma Unreferenced (Variant);
      begin
         case Current is
            when Cmax_E => return Crossflow_Cmax_Mixed_Effectiveness (Args (1), Args (2));
            when Cmin_E => return Crossflow_Cmin_Mixed_Effectiveness (Args (1), Args (2));
            when Both_E => return Crossflow_Both_Mixed_Effectiveness (Args (1), Args (2));
            when Cmax_N => return Crossflow_Cmax_Mixed_Ntu (Args (1), Args (2));
            when Cmin_N => return Crossflow_Cmin_Mixed_Ntu (Args (1), Args (2));
         end case;
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      procedure Replay_All is
         T : constant F.Table := F.Read ("../tests/fixtures/values" &
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
         R : F.Report;
         type Counts is array (Function_Id) of Natural;
         Expected : constant Counts :=
           (151, 151, 151, (if Real'Machine_Mantissa = 24 then 116 else 134),
            (if Real'Machine_Mantissa = 24 then 124 else 132));
         Errors : constant Counts :=
           (7, 7, 7, 26, (if Real'Machine_Mantissa = 24 then 19 else 17));
      begin
         for Id in Function_Id loop
            Current := Id;
            case Id is
               when Cmax_E => Replay (T, "crossflow_cmax_mixed_effectiveness", R);
               when Cmin_E => Replay (T, "crossflow_cmin_mixed_effectiveness", R);
               when Both_E => Replay (T, "crossflow_both_mixed_effectiveness", R);
               when Cmax_N => Replay (T, "crossflow_cmax_mixed_ntu", R);
               when Cmin_N => Replay (T, "crossflow_cmin_mixed_ntu", R);
            end case;
            Assert (R.Rows = Expected (Id) and R.Error_Rows = Errors (Id), "row counts");
         end loop;
      end Replay_All;
      procedure Properties is
         type Values is array (Positive range <>) of Real;
         Ntus : constant Values := [1.0E-9, 0.01, 0.125, 1.0, 5.0, 1.0E4];
         Ratios : constant Values := [0.0, 0.4, 1.0];
         Round_Ntus : constant Values := [1.0E-5, 0.7, 3.0];
         E, N : Types.Result;
         Expected, A, B : Real;
      begin
         for T of Ntus loop
            A := Crossflow_Cmax_Mixed_Effectiveness (T, 1.0).Value;
            B := Crossflow_Cmin_Mixed_Effectiveness (T, 1.0).Value;
            Assert (abs (A - B) <= 4.0 * Math.Epsilon * abs B, "equal capacity");
            Expected := -Math.Exp_M1 (-T);
            for Id in Cmax_E .. Both_E loop
               Current := Id;
               E := Evaluate ("", [T, 0.0]);
               Assert (E.Ok and then abs (E.Value - Expected) <=
                       4.0 * Math.Epsilon * abs Expected, "phase change");
            end loop;
         end loop;
         for Cr of Ratios loop
            for T of Round_Ntus loop
               for Id in Cmax_E .. Cmin_E loop
                  Current := Id;
                  E := Evaluate ("", [T, Cr]);
                  Current := (if Id = Cmax_E then Cmax_N else Cmin_N);
                  N := Evaluate ("", [E.Value, Cr]);
                  Assert (N.Ok and then abs (N.Value - T) <=
                    Real'Max (1.0E-9, 128.0 * Math.Epsilon) * T, "round trip");
               end loop;
            end loop;
         end loop;
         E := Crossflow_Both_Mixed_Effectiveness (1.0E-9, 0.5);
         Assert (abs (E.Value - 1.0E-9) <=
           Real'Max (1.0E-8, 4.0 * Math.Epsilon) * 1.0E-9, "small NTU");
         A := Crossflow_Both_Mixed_Effectiveness (0.124, 0.5).Value;
         B := Crossflow_Both_Mixed_Effectiveness (0.125, 0.5).Value;
         Assert (abs (A - B) < 0.01, "series switch");
         E := Crossflow_Cmax_Mixed_Ntu (0.9, 1.0);
         Assert (not E.Ok and then E.Failure.Kind = Ricemath_Ht_Hx.No_Value,
                 "unattainable effectiveness");
      end Properties;
   begin
      Replay_All;
      Properties;
   end Checks;
   procedure Float_Check is new Checks (Float);
   procedure Long_Check is new Checks (Long_Float);
begin
   Float_Check;
   Long_Check;
end Crossflow_Mixed_Tests;
