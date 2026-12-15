with Ada.Strings.Fixed;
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
      use type Ricemath_Ht_Hx.Error_Kind;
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
           [151, 151, 151, (if Real'Machine_Mantissa = 24 then 116 else 134),
            (if Real'Machine_Mantissa = 24 then 124 else 132)];
         Errors : constant Counts :=
           [7, 7, 7, 26, (if Real'Machine_Mantissa = 24 then 19 else 17)];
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
      procedure Both_Inverse is
         Current_Peak : Boolean := False;
         function Both_Evaluate (Variant : String; Args : F.Real_Array) return Types.Result is
            pragma Unreferenced (Variant);
            P : Peak_Result;
         begin
            if Current_Peak then
               P := Crossflow_Both_Mixed_Peak (Args (1));
               if not P.Ok then
                  return Types.Failure (P.Failure);
               end if;
               return Types.Success (P.Ntu);
            end if;
            return Crossflow_Both_Mixed_Ntu (Args (1), Args (2));
         end Both_Evaluate;
         procedure Replay_Both is new F.Replay (Both_Evaluate);
         T : constant F.Table := F.Read ("../tests/data/both_mixed_inverse" &
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
         R : F.Report;
         P : Peak_Result;
         E, N : Types.Result;
         type Values is array (Positive range <>) of Real;
         Ratios : constant Values := [0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
      begin
         Replay_Both (T, "crossflow_both_mixed_ntu", R);
         Assert (R.Rows > 0, "both inverse rows");
         Current_Peak := True;
         Replay_Both (T, "crossflow_both_mixed_peak", R);
         Assert (R.Rows > 0, "peak rows");
         for Cr of Ratios loop
            P := Crossflow_Both_Mixed_Peak (Cr);
            Assert (P.Ok, "peak exists");
            Assert (P.Effectiveness >=
              Crossflow_Both_Mixed_Effectiveness (P.Ntu * 0.9, Cr).Value and then
              P.Effectiveness >=
              Crossflow_Both_Mixed_Effectiveness (P.Ntu * 1.1, Cr).Value, "maximum");
            E := Crossflow_Both_Mixed_Effectiveness (P.Ntu * 0.5, Cr);
            N := Crossflow_Both_Mixed_Ntu (E.Value, Cr);
            Assert (N.Ok and then abs (N.Value - P.Ntu * 0.5) <=
              256.0 * Math.Epsilon * P.Ntu * 0.5, "rising round trip");
            N := Crossflow_Both_Mixed_Ntu (P.Effectiveness, Cr);
            Assert (not N.Ok and then N.Failure.Kind = Ricemath_Ht_Hx.No_Value, "at peak");
            Assert (Crossflow_Both_Mixed_Ntu (0.0, Cr).Value = 0.0, "zero inverse");
         end loop;
         Assert (not Crossflow_Both_Mixed_Peak (0.0).Ok, "zero ratio peak");
      end Both_Inverse;
      procedure Edge_Checks is
         type Words is array (Positive range <>) of String (1 .. 4);
         Bad : constant Words := ["-1  ", "2   ", "nan ", "inf ", "-inf"];
         E : Types.Result;
         P : Peak_Result;
         A : Real;
      begin
         for Word of Bad loop
            A := F.Number (Ada.Strings.Fixed.Trim (Word, Ada.Strings.Both));
            P := Crossflow_Both_Mixed_Peak (A);
            Assert (not P.Ok and then P.Failure.Kind = Ricemath_Ht_Hx.Invalid_Input
              and then Ricemath_Ht_Hx.Image (P.Failure.Name) = "cr", "bad peak ratio");
            for Id in Function_Id loop
               Current := Id;
               E := Evaluate ("", [0.5, A]);
               Assert (not E.Ok and then E.Failure.Kind = Ricemath_Ht_Hx.Invalid_Input
                 and then Ricemath_Ht_Hx.Image (E.Failure.Name) = "cr", "bad ratio");
               E := Evaluate ("", [F.Number ("nan"), A]);
               Assert (not E.Ok and then Ricemath_Ht_Hx.Message (E.Failure) =
                 (if Id in Cmax_E .. Both_E then
                   "invalid input ntu: must be finite and at least 0" else
                   "invalid input effectiveness: must be finite, at least 0 and at most 1"),
                 "first input error text and order");
            end loop;
            E := Crossflow_Both_Mixed_Ntu (A, 0.5);
            Assert (not E.Ok, "bad both inverse effectiveness");
            E := Crossflow_Both_Mixed_Ntu (0.5, A);
            Assert (not E.Ok, "bad both inverse ratio");
         end loop;
         A := Real'Succ (0.0);
         for Id in Cmax_E .. Both_E loop
            Current := Id;
            E := Evaluate ("", [A, 0.5]);
            Assert (E.Ok and then E.Value >= 0.0 and then E.Value <= A,
              "subnormal NTU");
            E := Evaluate ("", [0.7, A]);
            Assert (E.Ok and then E.Value >= 0.0 and then E.Value <= 1.0,
              "subnormal ratio bounds");
            if Id /= Both_E then
               Assert (abs (E.Value + Math.Exp_M1 (-0.7)) <=
                 4.0 * Math.Epsilon, "one mixed subnormal ratio");
            end if;
         end loop;
         P := Crossflow_Both_Mixed_Peak (A);
         Assert (P.Ok and then Math.Is_Finite (P.Ntu) and then P.Ntu > 2.0
           and then P.Effectiveness <= 1.0, "subnormal peak");
         E := Crossflow_Both_Mixed_Ntu (1.0, 0.0);
         Assert (not E.Ok and then Ricemath_Ht_Hx.Message (E.Failure) =
           "no value: the result is not a finite value of the type", "endpoint text");
      end Edge_Checks;
   begin
      Replay_All;
      Properties;
      Both_Inverse;
      Edge_Checks;
   end Checks;
   procedure Float_Check is new Checks (Float);
   procedure Long_Check is new Checks (Long_Float);
begin
   Float_Check;
   Long_Check;
end Crossflow_Mixed_Tests;
