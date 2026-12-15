with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support; with Ricemath_Floats;
with Ricemath_Ht_Hx; with Ricemath_Crossflow_Mixed;
procedure Crossflow_Mixed_Tests with SPARK_Mode => Off is
   --  Replay and arithmetic properties run in both precisions.
   generic type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package M is new Ricemath_Crossflow_Mixed (Real, Types);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      use M; use Types; use Ricemath_Ht_Hx; subtype Result is Types.Result;
      type Id is (Cmax_E, Cmin_E, Both_E, Cmax_N, Cmin_N, Both_N, Peak);
      Current : Id := Cmax_E;
      function Evaluate (Variant : String; Args : F.Real_Array) return Result is
         pragma Unreferenced (Variant);
         A : constant Real := Args (1); B : constant Real := (if Args'Length > 1 then Args (2) else 0.0); P : Peak_Result;
      begin
         case Current is
            when Cmax_E => return Crossflow_Cmax_Mixed_Effectiveness (A, B);
            when Cmin_E => return Crossflow_Cmin_Mixed_Effectiveness (A, B);
            when Both_E => return Crossflow_Both_Mixed_Effectiveness (A, B);
            when Cmax_N => return Crossflow_Cmax_Mixed_Ntu (A, B);
            when Cmin_N => return Crossflow_Cmin_Mixed_Ntu (A, B);
            when Both_N => return Crossflow_Both_Mixed_Ntu (A, B);
            when Peak => P := Crossflow_Both_Mixed_Peak (A);
               return (if P.Ok then Success (P.Ntu) else Failure (P.Failure));
         end case;
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      function Name (I : Id) return String is ("crossflow_" & (case I is
         when Cmax_E => "cmax_mixed_effectiveness", when Cmin_E => "cmin_mixed_effectiveness",
         when Both_E => "both_mixed_effectiveness", when Cmax_N => "cmax_mixed_ntu",
         when Cmin_N => "cmin_mixed_ntu", when Both_N => "both_mixed_ntu", when Peak => "both_mixed_peak"));
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      T : constant F.Table := F.Read ("../tests/fixtures/values" & Suffix);
      B : constant F.Table := F.Read ("../tests/data/both_mixed_inverse" & Suffix);
      R : F.Report; E, N : Result; P : Peak_Result; A, Expected : Real;
      type Values is array (Positive range <>) of Real;
      Ntus : constant Values := [1.0E-9, 0.01, 0.125, 1.0, 5.0, 1.0E4];
      Ratios : constant Values := [0.0, 0.4, 1.0]; Round_Ntus : constant Values := [1.0E-5, 0.7, 3.0];
   begin
      for I in Id loop
         Current := I; Replay ((if I <= Cmin_N then T else B), Name (I), R);
         Assert (R.Rows > 0 and R.Error_Rows > 0, "fixture values and errors");
      end loop;
      for X of Ntus loop
         A := Crossflow_Cmax_Mixed_Effectiveness (X, 1.0).Value;
         Expected := Crossflow_Cmin_Mixed_Effectiveness (X, 1.0).Value;
         Assert (abs (A - Expected) <= 4.0 * Math.Epsilon * abs Expected, "equal capacity");
         Expected := -Math.Exp_M1 (-X);
         for I in Cmax_E .. Both_E loop
            Current := I; E := Evaluate ("", [X, 0.0]);
            Assert (E.Ok and then abs (E.Value - Expected) <= 4.0 * Math.Epsilon * abs Expected, "phase change");
         end loop;
      end loop;
      for Cr of Ratios loop
         for X of Round_Ntus loop
            for I in Cmax_E .. Cmin_E loop
               Current := I; E := Evaluate ("", [X, Cr]); Current := (if I = Cmax_E then Cmax_N else Cmin_N);
               N := Evaluate ("", [E.Value, Cr]);
               Assert (N.Ok and then abs (N.Value - X) <= Real'Max (1.0E-9, 128.0 * Math.Epsilon) * X, "round trip");
            end loop;
         end loop; end loop;
      E := Crossflow_Both_Mixed_Effectiveness (1.0E-9, 0.5);
      Assert (abs (E.Value - 1.0E-9) <= Real'Max (1.0E-8, 4.0 * Math.Epsilon) * 1.0E-9, "small NTU");
      A := Crossflow_Both_Mixed_Effectiveness (0.124, 0.5).Value;
      Assert (abs (A - Crossflow_Both_Mixed_Effectiveness (0.125, 0.5).Value) < 0.01, "series switch");
      E := Crossflow_Cmax_Mixed_Ntu (0.9, 1.0); Assert (not E.Ok and then E.Failure.Kind = No_Value, "unattainable");
      P := Crossflow_Both_Mixed_Peak (0.5); E := Crossflow_Both_Mixed_Ntu (P.Effectiveness, 0.5);
      Assert (not E.Ok and then E.Failure.Kind = No_Value, "peak excluded");
   end Checks;
   procedure Single is new Checks (Float); procedure Double is new Checks (Long_Float);
begin
   Single; Double;
end Crossflow_Mixed_Tests;
