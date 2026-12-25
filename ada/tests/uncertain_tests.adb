with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Ht_Hx;
with Ricemath_Flow;
with Ricemath_Measured;
with Ricemath_Measured_Flow;
with Ricemath_Flow_Inverse;
with Ricemath_Measured_Inverse;
with Ricemath_Lmtd;
with Ricemath_Measured_Lmtd;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Measured_Crossflow_Unmixed;
with Ricemath_Crossflow_Mixed;
with Ricemath_Measured_Crossflow_Mixed;
procedure Uncertain_Tests with SPARK_Mode => Off is
   --  Uncertain overloads of the flow functions, in both precisions.
   generic type Real is digits <>;
   Tolerance : Real;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Plain is new Ricemath_Flow (Real, Types);
      package Meas is new Ricemath_Measured (Real);
      package Flow is new Ricemath_Measured_Flow (Real, Types, Plain, Meas);
      package Inv_Plain is new Ricemath_Flow_Inverse (Real, Types);
      package Inv is new Ricemath_Measured_Inverse (Real, Types, Inv_Plain, Meas);
      package Lm_Plain is new Ricemath_Lmtd (Real, Types);
      package Lm is new Ricemath_Measured_Lmtd (Real, Types, Lm_Plain, Meas);
      package Cu_Plain is new Ricemath_Crossflow_Unmixed (Real, Types);
      package Cu is new Ricemath_Measured_Crossflow_Unmixed (Real, Types, Cu_Plain, Meas);
      package Cm_Plain is new Ricemath_Crossflow_Mixed (Real, Types);
      package Cm is new Ricemath_Measured_Crossflow_Mixed (Real, Types, Cm_Plain, Meas);
      use Plain; use Flow; use Meas;

      Volatile_Big : Real := Real'Last with Volatile;
      pragma Warnings (Off, Volatile_Big);
      Inf          : constant Real := Volatile_Big * 2.0;
      Nan          : constant Real := Inf - Inf;

      function Near (A, B : Real) return Boolean
      is (abs (A - B) <= Tolerance * (1.0 + abs B));

      function Has (Text, Part : String) return Boolean
      is (Ada.Strings.Fixed.Index (Text, Part) > 0);

      --  Given the reference table, each call agrees with value and derivative.
      procedure Reference is
         File : Ada.Text_IO.File_Type;
         Seen : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
               T2   : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1);
               T3   : constant Natural :=
                 (if T2 = 0 then 0 else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T2 + 1));
            begin
               if T1 > 0 and then T2 > 0
                 and then Line (Line'First .. T1 - 1) in
                   "p3:counterflow_effectiveness:-:-" | "p3:parallel_flow_effectiveness:-:-"
                   | "p3:phase_change_effectiveness:-:-"
               then
                  declare
                     Name  : constant String := Line (Line'First .. T1 - 1);
                     Args  : constant String := Line (T1 + 1 .. T2 - 1);
                     Comma : constant Natural := Ada.Strings.Fixed.Index (Args, ",");
                     Ntu   : constant Real := Real'Value (Args (Args'First .. (if Comma = 0 then Args'Last else Comma - 1)));
                     Cr    : constant Real := (if Comma = 0 then 0.0 else Real'Value (Args (Comma + 1 .. Args'Last)));
                     Cell  : constant String := Line (T2 + 1 .. (if T3 = 0 then Line'Last else T3 - 1));
                     Sep   : constant Natural := Ada.Strings.Fixed.Index (Cell, ",");
                     Want1 : constant Real :=
                       Real'Value (Cell (Cell'First .. (if Sep = 0 then Cell'Last else Sep - 1)));
                     Want2 : constant Real := (if Sep = 0 then 0.0 else Real'Value (Cell (Sep + 1 .. Cell'Last)));
                     R     : constant Measured_Result :=
                       (if Name = "p3:counterflow_effectiveness:-:-"
                        then Counterflow_Effectiveness ((Ntu, 0.01), (Cr, 0.0))
                        elsif Name = "p3:parallel_flow_effectiveness:-:-"
                        then Parallel_Flow_Effectiveness ((Ntu, 0.01), (Cr, 0.0))
                        else Phase_Change_Effectiveness ((Ntu, 0.01)));
                     P     : constant Types.Result :=
                       (if Name = "p3:counterflow_effectiveness:-:-"
                        then Counterflow_Effectiveness (Ntu, Cr)
                        elsif Name = "p3:parallel_flow_effectiveness:-:-"
                        then Parallel_Flow_Effectiveness (Ntu, Cr)
                        else Phase_Change_Effectiveness (Ntu));
                  begin
                     Assert (R.Ok and then P.Ok, "call ok " & Name);
                     Assert (Value (R) = P.Value, "same bits " & Name);
                     Assert (Near (R.Grad (1), Want1) and then Near (R.Grad (2), Want2), "gradient " & Name);
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen = 11, "all reference rows replayed");
      end Reference;

      --  Given the phase_change_ntu rows, the gradient agrees, the value has the plain bits and the edge cases hold.
      procedure Phase_Change_Ntu_Reference is
         File : Ada.Text_IO.File_Type;
         Seen : Natural := 0;
         Tab  : constant String := "" & ASCII.HT;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab);
            begin
               if T1 > 0 and then Line (Line'First .. T1 - 1) = "phase_change_ntu" then
                  declare
                     T2 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
                     T3 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
                     T4 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T3 + 1);
                     E  : constant Real := Real'Value (Line (T1 + 1 .. T2 - 1));
                     W1 : constant Real := Real'Value (Line (T3 + 1 .. T4 - 1));
                     R  : constant Measured_Result := Inv.Phase_Change_Ntu ((E, 0.01));
                     P  : constant Types.Result := Inv_Plain.Phase_Change_Ntu (E);
                  begin
                     Assert (R.Ok and then P.Ok, "phase change ntu ok");
                     Assert (Value (R) = P.Value, "phase change ntu same bits");
                     Assert (Near (R.Grad (1), W1), "phase change ntu gradient");
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen = 3, "phase change ntu rows replayed");
         --  Near the limit: 1 +/- 2 std_dev leaves the range.
         Assert (Inv.Phase_Change_Ntu ((0.999, 0.01)).Ok
                 and then Has (Image (Inv.Phase_Change_Ntu ((0.999, 0.01))), "near_limit"),
                 "phase change ntu near limit");
         --  An input out of range is an error, as for the plain call.
         Assert (not Inv.Phase_Change_Ntu ((1.5, 0.01)).Ok, "phase change ntu range");
         Assert (not Inv.Phase_Change_Ntu ((0.5, -1.0)).Ok, "phase change ntu bad std_dev");
      end Phase_Change_Ntu_Reference;

      --  Given the reference rows of the inverse forms, the gradient agrees and the value has the plain bits.
      procedure Inverse_Reference is
         File : Ada.Text_IO.File_Type;
         Seen : Natural := 0;
         Tab  : constant String := "" & ASCII.HT;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab);
            begin
               if T1 > 0
                 and then Line (Line'First .. T1 - 1) in "counterflow_ntu" | "parallel_flow_ntu"
               then
                  declare
                     Counter : constant Boolean := Line (Line'First .. T1 - 1) = "counterflow_ntu";
                     T2 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
                     T3 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
                     T4 : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T3 + 1);
                     E  : constant Real := Real'Value (Line (T1 + 1 .. T2 - 1));
                     Cr : constant Real := Real'Value (Line (T2 + 1 .. T3 - 1));
                     W1 : constant Real := Real'Value (Line (T3 + 1 .. T4 - 1));
                     W2 : constant Real := Real'Value (Line (T4 + 1 .. Line'Last));
                     R  : constant Measured_Result :=
                       (if Counter then Inv.Counterflow_Ntu ((E, 0.01), (Cr, 0.0))
                        else Inv.Parallel_Flow_Ntu ((E, 0.01), (Cr, 0.0)));
                     P  : constant Types.Result :=
                       (if Counter then Inv_Plain.Counterflow_Ntu (E, Cr)
                        else Inv_Plain.Parallel_Flow_Ntu (E, Cr));
                  begin
                     Assert (R.Ok and then P.Ok, "inverse call ok");
                     Assert (Value (R) = P.Value, "inverse same bits");
                     Assert (Near (R.Grad (1), W1) and then Near (R.Grad (2), W2), "inverse gradient");
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen = 8, "all inverse rows replayed");
      end Inverse_Reference;

      --  Given the log mean, the gradient agrees with a central difference and the bits are the plain bits.
      procedure Lmtd_Checks is
         H    : constant Real := 1.0E-3;
         Hi   : constant Real := 100.0;
         Ho   : constant Real := 60.0;
         Ci   : constant Real := 20.0;
         Co   : constant Real := 50.0;
         R    : constant Measured_Result :=
           Lm.Counterflow_Lmtd ((Hi, 0.5), (Ho, 0.5), (Ci, 0.5), (Co, 0.5));
         P    : constant Types.Result := Lm_Plain.Counterflow_Lmtd (Hi, Ho, Ci, Co);
         Q    : constant Measured_Result :=
           Lm.Parallel_Flow_Lmtd ((Hi, 0.5), (Ho, 0.5), (Ci, 0.5), (Co, 0.5));
         PP   : constant Types.Result := Lm_Plain.Parallel_Flow_Lmtd (Hi, Ho, Ci, Co);
         L    : constant Measured_Result := Lm.Log_Mean_Temperature_Difference ((50.0, 1.0), (40.0, 1.0));
         Eq   : constant Measured_Result := Lm.Log_Mean_Temperature_Difference ((40.0, 1.0), (40.0, 1.0));
         Low  : constant Measured_Result := Lm.Log_Mean_Temperature_Difference ((1.0, 0.6), (40.0, 1.0));
         Up   : constant Types.Result := Lm_Plain.Log_Mean_Temperature_Difference (50.0 + H, 40.0);
         Dn   : constant Types.Result := Lm_Plain.Log_Mean_Temperature_Difference (50.0 - H, 40.0);
         Cf   : constant Types.Result := Lm_Plain.Counterflow_Lmtd (Hi + H, Ho, Ci, Co);
         Cb   : constant Types.Result := Lm_Plain.Counterflow_Lmtd (Hi - H, Ho, Ci, Co);
      begin
         Assert (R.Ok and then P.Ok and then Value (R) = P.Value, "counterflow lmtd bits");
         Assert (Q.Ok and then PP.Ok and then Value (Q) = PP.Value, "parallel lmtd bits");
         if Real'Digits > 10 then
            Assert (L.Ok and then abs (L.Grad (1) - (Up.Value - Dn.Value) / (2.0 * H)) < 1.0E-6, "lmtd gradient");
            Assert (abs (R.Grad (1) - (Cf.Value - Cb.Value) / (2.0 * H)) < 1.0E-6, "counterflow gradient");
         end if;
         --  Equal ends: the limit 1/2 for both partial derivatives.
         Assert (Eq.Ok and then Near (Eq.Grad (1), 0.5) and then Near (Eq.Grad (2), 0.5), "equal ends");
         --  An end within 2 std_dev of zero gives the note.
         Assert (Low.Ok and then Low.Note = Near_Limit, "lmtd near limit");
         Assert (not Lm.Log_Mean_Temperature_Difference ((-1.0, 0.0), (40.0, 1.0)).Ok, "lmtd error");
      end Lmtd_Checks;

      procedure Rules is
         R : Measured_Result;
      begin
         --  Plain literals compile without a qualified expression and keep the plain type.
         declare
            P : constant Types.Result := Counterflow_Effectiveness (0.5, 0.5);
         begin
            Assert (P.Ok, "plain literal call");
         end;
         --  Exact inputs give std_dev 0.
         R := Counterflow_Effectiveness ((2.0, 0.0), (0.3, 0.0));
         Assert (R.Ok and then R.Std_Dev = 0.0 and then R.Note = None and then Image (R) = "", "exact");
         --  Variance rule: identity and full correlation.
         R := Parallel_Flow_Effectiveness ((2.0, 0.01), (0.3, 0.01));
         declare
            G : constant Gradient := R.Grad;
            C : constant Correlation := [[1.0, 1.0], [1.0, 1.0]];
            F : constant Measured_Result := Parallel_Flow_Effectiveness ((2.0, 0.01), (0.3, 0.01), C);
         begin
            Assert (Near (R.Std_Dev * R.Std_Dev, 1.0E-4 * (G (1) ** 2 + G (2) ** 2)), "identity variance");
            Assert (Near (F.Std_Dev, 0.01 * abs (G (1) + G (2))), "full correlation");
         end;
         --  near_limit: full result, success, note names the input.
         R := Counterflow_Effectiveness ((0.1, 0.06), (0.5, 0.0));
         Assert (R.Ok and then R.Note = Near_Limit and then Has (Image (R), "ntu"), "near limit ntu");
         R := Phase_Change_Effectiveness ((1.0, 0.0));
         Assert (R.Ok and then R.Note = None, "no note far from the limit");
         R := Parallel_Flow_Effectiveness ((1.0, 0.0), (0.9, 0.06));
         Assert (R.Ok and then Has (Image (R), "cr"), "near limit cr");
         --  Errors name the reason.
         R := Counterflow_Effectiveness ((1.0, -1.0), (0.5, 0.0));
         Assert (not R.Ok and then Ricemath_Ht_Hx.Message (R.Failure) (1 .. 22) = "invalid input std_dev:", "negative");
         R := Counterflow_Effectiveness ((1.0, 0.0), (0.5, Inf));
         Assert (not R.Ok and then Ricemath_Ht_Hx.Message (R.Failure) (1 .. 22) = "invalid input std_dev:", "inf");
         R := Counterflow_Effectiveness ((1.0, Nan), (0.5, 0.0));
         Assert (not R.Ok and then Ricemath_Ht_Hx.Message (R.Failure) (1 .. 22) = "invalid input std_dev:", "nan");
         R := Counterflow_Effectiveness ((1.0, 0.0), (1.5, 0.0));
         Assert (not R.Ok and then Has (Ricemath_Ht_Hx.Message (R.Failure), "cr"), "out of range");
         --  Seam at cr = 1: a corner with std_dev = u + s and the note.
         R := Counterflow_Effectiveness ((2.0, 0.1), (1.0, 0.01));
         Assert (R.Ok and then R.Note = Near_Limit and then Has (Image (R), "corner"), "corner");
         Assert (Near (R.Grad (1) * R.Std_Dev, 1.0 / 9.0 * R.Std_Dev), "corner gradient scaled at most by u+s");
         --  An unavailable output raises on read.
         R := Unavailable ("jump");
         begin
            declare
               V : constant Real := Value (R);
            begin
               Assert (V < 0.0, "not reached");
            end;
         exception
            when Unavailable_Output => null;
         end;
      end Rules;
      --  The approximate unmixed crossflow form: same bits, gradient against a central
      --  difference of the plain call, the ntu = 0 slope, the range note and the errors.
      procedure Crossflow_Approx_Checks is
         type Pair is array (1 .. 3) of Real;
         Ntus : constant Pair := [0.5, 2.0, 7.5];
         Crs  : constant Pair := [0.0, 0.6, 1.0];  --  0 and 1 are the ends: the d cr check skips them
         H    : constant Real := (if Real'Digits > 8 then 1.0E-6 else 1.0E-2);
         Tol  : constant Real := (if Real'Digits > 8 then 1.0E-6 else 5.0E-2);
      begin
         for N of Ntus loop
            for C of Crs loop
               declare
                  R  : constant Measured_Result := Cu.Crossflow_Unmixed_Effectiveness_Approx ((N, 0.01), (C, 0.0));
                  P  : constant Types.Result := Cu_Plain.Crossflow_Unmixed_Effectiveness_Approx (N, C);
                  Hn : constant Real := H * N;
                  Dn : constant Real :=
                    (Cu_Plain.Crossflow_Unmixed_Effectiveness_Approx (N + Hn, C).Value
                     - Cu_Plain.Crossflow_Unmixed_Effectiveness_Approx (N - Hn, C).Value) / (2.0 * Hn);
                  Dc : constant Real :=
                    (if C >= 1.0 or else C = 0.0 then 0.0
                     else (Cu_Plain.Crossflow_Unmixed_Effectiveness_Approx (N, C + H).Value
                           - Cu_Plain.Crossflow_Unmixed_Effectiveness_Approx (N, C - H).Value)
                          / (2.0 * H));
               begin
                  Assert (R.Ok and then P.Ok, "approx ok");
                  Assert (Value (R) = P.Value, "approx same bits");
                  Assert (abs (R.Grad (1) - Dn) <= Tol * (1.0 + abs Dn), "approx d ntu");
                  if C < 1.0 and then C > 0.0 then
                     Assert (abs (R.Grad (2) - Dc) <= Tol * (1.0 + abs Dc), "approx d cr");
                  end if;
               end;
            end loop;
         end loop;
         --  Correlated inputs: the combined std_dev follows the correlation.
         declare
            Rho : constant Correlation := [[1.0, 1.0], [1.0, 1.0]];
            A   : constant Measured_Result := Cu.Crossflow_Unmixed_Effectiveness_Approx ((2.0, 0.1), (0.5, 0.05), Rho);
            I   : constant Measured_Result := Cu.Crossflow_Unmixed_Effectiveness_Approx ((2.0, 0.1), (0.5, 0.05));
            Want : constant Real := abs (A.Grad (1) * 0.1 + A.Grad (2) * 0.05);
         begin
            Assert (A.Ok and then I.Ok, "approx corr ok");
            Assert (abs (A.Std_Dev - Want) <= Tol * Want, "approx correlated std_dev");
            Assert (I.Std_Dev < A.Std_Dev or else A.Grad (1) * A.Grad (2) <= 0.0, "approx identity differs");
         end;
         --  Seam: cr = 1 is inside the range; cr + 2 std_dev above 1 gives a note.
         Assert (Cu.Crossflow_Unmixed_Effectiveness_Approx ((2.0, 0.1), (0.95, 0.05)).Note = Near_Limit, "approx near cr");
         Assert (Cu.Crossflow_Unmixed_Effectiveness_Approx ((0.1, 0.1), (0.5, 0.0)).Note = Near_Limit, "approx near ntu");
         Assert (Cu.Crossflow_Unmixed_Effectiveness_Approx ((2.0, 0.1), (0.5, 0.0)).Note = None, "approx no note");
         --  ntu = 0: exact input is a plain zero, an uncertain input is unavailable.
         Assert (Cu.Crossflow_Unmixed_Effectiveness_Approx ((0.0, 0.0), (0.5, 0.0)).Note = None, "approx ntu 0 exact");
         Assert (Cu.Crossflow_Unmixed_Effectiveness_Approx ((0.0, 0.1), (0.5, 0.0)).Note = Unavailable, "approx ntu 0 unavailable");
         Assert (not Cu.Crossflow_Unmixed_Effectiveness_Approx ((-1.0, 0.1), (0.5, 0.0)).Ok, "approx bad ntu");
         Assert (not Cu.Crossflow_Unmixed_Effectiveness_Approx ((1.0, -0.1), (0.5, 0.0)).Ok, "approx bad std_dev");
      end Crossflow_Approx_Checks;
      --  The one-mixed crossflow forms against the reference rows (tab separated: name, two
      --  inputs, two partial derivatives), the plain bits, a small cr, and the notes.
      procedure Crossflow_Mixed_Checks is
         File : Ada.Text_IO.File_Type;
         Seen : Natural := 0;
         Tab  : constant String := "" & ASCII.HT;

         function Field (Line : String; K : Positive) return String is
            From : Positive := Line'First;
         begin
            for J in 2 .. K loop
               From := Ada.Strings.Fixed.Index (Line, Tab, From) + 1;
            end loop;
            declare
               To : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, From);
            begin
               return Line (From .. (if To = 0 then Line'Last else To - 1));
            end;
         end Field;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Name : constant String := Field (Line, 1);
            begin
               if Name in "crossflow_cmax_mixed_effectiveness" | "crossflow_cmin_mixed_effectiveness"
                          | "crossflow_cmax_mixed_ntu" | "crossflow_cmin_mixed_ntu"
               then
                  declare
                     X0 : constant Real := Real'Value (Field (Line, 2));
                     X1 : constant Real := Real'Value (Field (Line, 3));
                     W0 : constant Real := Real'Value (Field (Line, 4));
                     W1 : constant Real := Real'Value (Field (Line, 5));
                     A  : constant Measured := (X0, 0.01);
                     B  : constant Measured := (X1, 0.0);
                     R  : constant Measured_Result :=
                       (if Name = "crossflow_cmax_mixed_effectiveness" then Cm.Crossflow_Cmax_Mixed_Effectiveness (A, B)
                        elsif Name = "crossflow_cmin_mixed_effectiveness" then Cm.Crossflow_Cmin_Mixed_Effectiveness (A, B)
                        elsif Name = "crossflow_cmax_mixed_ntu" then Cm.Crossflow_Cmax_Mixed_Ntu (A, B)
                        else Cm.Crossflow_Cmin_Mixed_Ntu (A, B));
                     P  : constant Types.Result :=
                       (if Name = "crossflow_cmax_mixed_effectiveness" then Cm_Plain.Crossflow_Cmax_Mixed_Effectiveness (X0, X1)
                        elsif Name = "crossflow_cmin_mixed_effectiveness" then Cm_Plain.Crossflow_Cmin_Mixed_Effectiveness (X0, X1)
                        elsif Name = "crossflow_cmax_mixed_ntu" then Cm_Plain.Crossflow_Cmax_Mixed_Ntu (X0, X1)
                        else Cm_Plain.Crossflow_Cmin_Mixed_Ntu (X0, X1));
                  begin
                     Assert (R.Ok and then P.Ok, "mixed ok " & Name);
                     Assert (Value (R) = P.Value, "mixed same bits " & Name);
                     Assert (Near (R.Grad (1), W0) and then Near (R.Grad (2), W1), "mixed gradient " & Name);
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen = 16, "mixed reference rows replayed");
         --  A small cr takes the series: it joins the direct formula without a jump.
         declare
            Half_Square : constant Real := (1.0 - Real'Machine (2.718281828459045) ** (-1)) ** 2 / 2.0;
            Lo : constant Measured_Result := Cm.Crossflow_Cmax_Mixed_Effectiveness ((1.0, 0.1), (1.0E-7, 0.0));
            Hi : constant Measured_Result := Cm.Crossflow_Cmax_Mixed_Effectiveness ((1.0, 0.1), (1.0E-3, 0.0));
            Z  : constant Measured_Result := Cm.Crossflow_Cmin_Mixed_Effectiveness ((1.0, 0.1), (0.0, 0.0));
            Zn : constant Measured_Result := Cm.Crossflow_Cmin_Mixed_Ntu ((0.4, 0.01), (0.0, 0.0));
         begin
            Assert (Lo.Ok and then Hi.Ok and then Z.Ok and then Zn.Ok, "mixed small cr ok");
            Assert (abs (Lo.Grad (2) + Half_Square) <= 1.0E-3, "mixed cr 0 slope");
            Assert (abs (Hi.Grad (2) - Lo.Grad (2)) <= 1.0E-2, "mixed slope joins");
            Assert (abs (Z.Grad (2) + 0.5) <= 1.0E-3, "mixed cmin cr 0 slope");
            Assert (Zn.Grad (2) > 0.0, "mixed ntu cr 0 slope");
         end;
         --  Correlated inputs and the notes.
         declare
            Rho : constant Correlation := [[1.0, -1.0], [-1.0, 1.0]];
            A   : constant Measured_Result := Cm.Crossflow_Cmax_Mixed_Effectiveness ((2.0, 0.1), (0.5, 0.05), Rho);
            Want : constant Real := abs (A.Grad (1) * 0.1 - A.Grad (2) * 0.05);
         begin
            Assert (A.Ok and then abs (A.Std_Dev - Want) <= Tolerance * 100.0 * (1.0 + Want), "mixed correlated std_dev");
            Assert (A.Note = None, "mixed no note");
         end;
         --  Seam at cr = 1 and the near-limit notes.
         Assert (Cm.Crossflow_Cmin_Mixed_Effectiveness ((2.0, 0.1), (1.0, 0.1)).Note = Near_Limit, "mixed seam cr 1");
         Assert (Cm.Crossflow_Cmax_Mixed_Ntu ((0.97, 0.02), (0.5, 0.0)).Note = Near_Limit, "mixed near e 1");
         --  e = 1 with cr = 1 gives an error; a bad std_dev gives an error.
         Assert (not Cm.Crossflow_Cmax_Mixed_Ntu ((1.0, 0.1), (1.0, 0.0)).Ok, "mixed e 1 cr 1");
         Assert (not Cm.Crossflow_Cmin_Mixed_Ntu ((0.5, -0.1), (0.5, 0.0)).Ok, "mixed bad std_dev");
         Assert (not Cm.Crossflow_Cmin_Mixed_Ntu ((0.5, 0.1), (0.5, 0.0), [[1.0]]).Ok, "mixed bad correlation");
      end Crossflow_Mixed_Checks;
   begin
      Reference;
      Crossflow_Mixed_Checks;
      Crossflow_Approx_Checks;
      Inverse_Reference;
      Phase_Change_Ntu_Reference;
      Lmtd_Checks;
      Rules;
   end Checks;
   procedure Check_Float is new Checks (Float, 1.0E-4);
   procedure Check_Long is new Checks (Long_Float, 1.0E-11);
begin
   Check_Float;
   Check_Long;
end Uncertain_Tests;
