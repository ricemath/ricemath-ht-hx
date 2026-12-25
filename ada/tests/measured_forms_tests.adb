with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Ht_Hx;
with Ricemath_Measured;
with Ricemath_Measured_Diff;
with Ricemath_Shell_Jx;
with Ricemath_Measured_Shell_Jx;
with Ricemath_Shell_Tube;
with Ricemath_Measured_Shell_Tube;
with Ricemath_Correction;
with Ricemath_Measured_Correction;
with Ricemath_Crossflow_Mixed;
with Ricemath_Measured_Crossflow_Mixed;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Measured_Crossflow_Unmixed;
with Ricemath_Crossflow_Inverse;
with Ricemath_Measured_Crossflow_Inverse;
with Ricemath_Rating;
with Ricemath_Measured_Rating;
with Ricemath_Lmtd;
with Ricemath_Measured_Lmtd_Arrangement;
procedure Measured_Forms_Tests with SPARK_Mode => Off is
   generic type Real is digits <>;
   Tolerance : Real;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Meas is new Ricemath_Measured (Real);
      package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
      package Jx_P is new Ricemath_Shell_Jx (Real, Types);
      package Jx is new Ricemath_Measured_Shell_Jx (Real, Types, Jx_P, Meas, Diff);
      package St_P is new Ricemath_Shell_Tube (Real, Types);
      package St is new Ricemath_Measured_Shell_Tube (Real, Types, St_P, Meas, Diff);
      package Co_P is new Ricemath_Correction (Real, Types);
      package Co is new Ricemath_Measured_Correction (Real, Types, Co_P, Meas, Diff);
      package Cm_P is new Ricemath_Crossflow_Mixed (Real, Types);
      package Cm is new Ricemath_Measured_Crossflow_Mixed (Real, Types, Cm_P, Meas, Diff);
      package Cu_P is new Ricemath_Crossflow_Unmixed (Real, Types);
      package Cu is new Ricemath_Measured_Crossflow_Unmixed (Real, Types, Cu_P, Meas, Diff);
      package Ci_P is new Ricemath_Crossflow_Inverse (Real, Types);
      package Ci is new Ricemath_Measured_Crossflow_Inverse (Real, Types, Ci_P, Meas, Diff);
      package Ra_P is new Ricemath_Rating (Real, Types);
      package Ra is new Ricemath_Measured_Rating (Real, Types, Ra_P, Meas, Diff);
      package Lm_P is new Ricemath_Lmtd (Real, Types);
      package Lm is new Ricemath_Measured_Lmtd_Arrangement (Real, Types, Lm_P, Meas, Diff);
      use Meas;

      Tab : constant String := "" & ASCII.HT;
      Layout_Counter : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);

      function Near (A, B : Real) return Boolean
      is (abs (A - B) <= Tolerance * (1.0 + abs B));

      type Reals is array (Positive range <>) of Real;

      --  Split a comma list into reals.
      function Split (S : String) return Reals is
         Comma : constant Natural := Ada.Strings.Fixed.Index (S, ",");
      begin
         if Comma = 0 then
            return [Real'Value (S)];
         end if;
         return Reals'[Real'Value (S (S'First .. Comma - 1))] & Split (S (Comma + 1 .. S'Last));
      end Split;

      function Meas_Of (V : Real) return Measured
      is ((Value => V, Std_Dev => 0.01));

      --  Given a reference name and inputs, call the Measured form and return the result of the output.
      function Run (Key : String; X : Reals) return Measured_Results is
         function M (I : Positive) return Measured is (Meas_Of (X (I)));
         function Parts (K : String; I : Positive) return String is
            Cnt : Natural := 1;
            First : Natural := K'First;
         begin
            for J in K'Range loop
               if K (J) = ':' then
                  if Cnt = I then
                     return K (First .. J - 1);
                  end if;
                  Cnt := Cnt + 1;
                  First := J + 1;
               end if;
            end loop;
            return K (First .. K'Last);
         end Parts;
         Fn   : constant String := Parts (Key, 2);
         Tag  : constant String := Parts (Key, 3);
         Cnt  : constant Natural := (if Tag in "1" | "2" | "3" | "4" then Natural'Value (Tag) else 1);
         Lay  : constant Ricemath_Ht_Hx.Arrangement :=
           (if Tag = "shell2" then (Kind => Ricemath_Ht_Hx.Shell_Tube, Shell_Passes => 2)
            elsif Tag = "crossflow_unmixed" then (Kind => Ricemath_Ht_Hx.Crossflow_Unmixed)
            else Layout_Counter);
         N    : constant St_P.Count := St_P.Count (Cnt);
      begin
         if Fn = "shell_tube_effectiveness" then
            return [St.Shell_Tube_Effectiveness (M (1), M (2), N)];
         elsif Fn = "shell_tube_ntu" then
            return [St.Shell_Tube_Ntu (M (1), M (2), N)];
         elsif Fn = "series_counterflow_effectiveness" then
            return [St.Series_Counterflow_Effectiveness (M (1), M (2), N)];
         elsif Fn = "series_counterflow_unit_effectiveness" then
            return [St.Series_Counterflow_Unit_Effectiveness (M (1), M (2), N)];
         elsif Fn = "series_parallel_effectiveness" then
            return [St.Series_Parallel_Effectiveness (M (1), M (2), N)];
         elsif Fn = "series_parallel_unit_effectiveness" then
            return [St.Series_Parallel_Unit_Effectiveness (M (1), M (2), N)];
         elsif Fn = "size_ua" then
            return [Ra.Size_Ua (Lay, M (1), M (2), M (3), M (4), M (5))];
         elsif Fn = "rate" then
            return Ra.Rate (Lay, M (1), M (2), M (3), M (4), M (5));
         elsif Fn = "counterflow_temperatures_at" then
            return Ra.Counterflow_Temperatures_At (M (1), M (2), M (3), M (4), M (5), M (6));
         elsif Fn = "parallel_flow_temperatures_at" then
            return Ra.Parallel_Flow_Temperatures_At (M (1), M (2), M (3), M (4), M (5), M (6));
         elsif Fn = "crossflow_cmax_mixed_effectiveness" then
            return [Cm.Crossflow_Cmax_Mixed_Effectiveness (M (1), M (2))];
         elsif Fn = "crossflow_cmin_mixed_effectiveness" then
            return [Cm.Crossflow_Cmin_Mixed_Effectiveness (M (1), M (2))];
         elsif Fn = "crossflow_both_mixed_effectiveness" then
            return [Cm.Crossflow_Both_Mixed_Effectiveness (M (1), M (2))];
         elsif Fn = "crossflow_cmax_mixed_ntu" then
            return [Cm.Crossflow_Cmax_Mixed_Ntu (M (1), M (2))];
         elsif Fn = "crossflow_cmin_mixed_ntu" then
            return [Cm.Crossflow_Cmin_Mixed_Ntu (M (1), M (2))];
         elsif Fn = "crossflow_both_mixed_ntu" then
            return [Cm.Crossflow_Both_Mixed_Ntu (M (1), M (2))];
         elsif Fn = "crossflow_unmixed_effectiveness" then
            return [Cu.Crossflow_Unmixed_Effectiveness (M (1), M (2))];
         elsif Fn = "crossflow_unmixed_ntu" then
            return [Ci.Crossflow_Unmixed_Ntu (M (1), M (2))];
         end if;
         return [];
      end Run;

      --  Index of the output named by the last field of the key.
      function Output_Index (Key : String) return Positive is
         Colon : Natural := 0;
      begin
         for J in Key'Range loop
            if Key (J) = ':' then
               Colon := J;
            end if;
         end loop;
         declare
            Last : constant String := Key (Colon + 1 .. Key'Last);
         begin
            return (if Last in "cold" | "t_hot_out" then 2 elsif Last = "t_cold_out" then 3 else 1);
         end;
      end Output_Index;

      --  Given each reference row of a new form, the gradient agrees with the reference.
      procedure Reference is
         File : Ada.Text_IO.File_Type;
         Seen : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab);
               T2   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
               Key  : constant String := Line (Line'First .. T1 - 1);
               P3   : constant Boolean := Key'Length > 3 and then Key (Key'First .. Key'First + 2) = "p3:";
               T3   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
               T4   : constant Natural := (if T3 = 0 then 0 else Ada.Strings.Fixed.Index (Line, Tab, T3 + 1));
            begin
               if Key not in "phase_change_ntu" | "counterflow_ntu" | "parallel_flow_ntu" then
                  declare
                     Xs    : constant Reals :=
                       (if P3 then Split (Line (T1 + 1 .. T2 - 1))
                        else Split (Line (T1 + 1 .. T2 - 1) & "," & Line (T2 + 1 .. T3 - 1)));
                     Wants : constant Reals :=
                       (if P3 then Split (Line (T2 + 1 .. (if T3 = 0 then Line'Last else T3 - 1)))
                        else Split (Line (T3 + 1 .. T4 - 1) & "," & Line (T4 + 1 .. Line'Last)));
                     R     : constant Measured_Results := Run ((if P3 then Key else "p3:" & Key), Xs);
                  begin
                     if R'Length > 0 then
                        declare
                           G : constant Meas.Measured_Result := R (R'First + Output_Index (Key) - 1);
                        begin
                           Assert (G.Ok, "form ok " & Key);
                           for I in Wants'Range loop
                              Assert (Near (G.Grad (I), Wants (I)), "gradient " & Key & Natural'Image (I));
                           end loop;
                        end;
                        Seen := Seen + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen > 40, "rows replayed");
      end Reference;

      --  Given plain inputs, each remaining form returns the bits of the plain call, a gradient
      --  and the errors of the plain call, and ua_from_temperatures takes five Measured inputs.
      procedure Spot is
         Mx : constant Measured := (0.5, 0.01);
         Pm : constant Measured := (0.3, 0.01);
         A1 : constant Types.Result := Jx_P.Shell_F_P (0.5, 0.3);
         B1 : constant Measured_Result := Jx.Shell_F_P (Mx, Pm);
         A2 : constant Types.Result := Co_P.Correction_Factor (Layout_Counter, 0.5, 0.3);
         B2 : constant Measured_Result := Co.Correction_Factor (Layout_Counter, Mx, Pm);
         B3 : constant Measured_Result := Co.Shell_Tube_Max_P ((0.5, 0.01), 2);
         B4 : constant Measured_Results := Cm.Crossflow_Both_Mixed_Peak ((0.5, 0.01));
         A5 : constant Types.Result :=
           Lm_P.Ua_From_Temperatures (Layout_Counter, 100.0, 60.0, 20.0, 40.0, 500.0);
         B5 : constant Measured_Result :=
           Lm.Ua_From_Temperatures
             (Layout_Counter, (100.0, 0.1), (60.0, 0.1), (20.0, 0.1), (40.0, 0.1), (500.0, 1.0));
         B6 : constant Measured_Result :=
           Lm.Mean_Temperature_Difference
             (Layout_Counter, (100.0, 0.1), (60.0, 0.1), (20.0, 0.1), (40.0, 0.1));
         B7 : constant Measured_Result := Ra.Effectiveness (Layout_Counter, Mx, Pm);
         B8 : constant Measured_Result := Ra.Ntu (Layout_Counter, Mx, Pm);
         B9 : constant Measured_Result := Cu.Crossflow_Unmixed_Effectiveness ((1.0, 0.01), Pm);
         Pr   : constant Measured_Results :=
           Lm.P_And_R ((20.0, 0.1), (40.0, 0.1), (100.0, 0.1), (80.0, 0.1));
         Pp   : constant Lm_P.Pr_Result := Lm_P.P_And_R (20.0, 40.0, 100.0, 80.0);
         Rt   : constant Measured_Results :=
           Ra.Rate (Layout_Counter, (100.0, 0.1), (20.0, 0.1), (2.0, 0.01), (3.0, 0.01), (4.0, 0.01));
         Bad : constant Measured_Result := Jx.Shell_F_P (Mx, (-1.0, 0.01));
         Corr : constant Measured_Result := Jx.Shell_F_P (Mx, Pm, Identity (3));
         Neg  : constant Measured_Result := Jx.Shell_F_P (Mx, (0.3, -1.0));
         Edge : constant Measured_Result := Jx.Shell_F_P ((0.5, 0.01), (0.0, 0.01));
      begin
         Assert (A1.Ok and then B1.Ok and then Value (B1) = A1.Value, "shell f bits");
         Assert (B1.Std_Dev > 0.0, "shell f std_dev");
         Assert (A2.Ok and then B2.Ok and then Value (B2) = A2.Value, "correction bits");
         Assert (B3.Ok, "max p");
         Assert (B4'Length = 2 and then B4 (1).Ok and then B4 (2).Ok, "peak has two outputs");
         Assert (A5.Ok and then B5.Ok and then Value (B5) = A5.Value, "ua bits");
         Assert (B5.Grad (5) /= 0.0 and then B5.Grad (1) /= 0.0, "ua gradient has five inputs");
         Assert (B6.Ok and then B7.Ok and then B8.Ok and then B9.Ok, "other forms ok");
         Assert
           (Pp.Ok and then Pr'Length = 2 and then Pr (1).Ok and then Value (Pr (1)) = Pp.P
            and then Value (Pr (2)) = Pp.R,
            "p and r are two Measured outputs");
         Assert (Rt'Length = 3 and then Rt (1).Ok and then Rt (3).Ok, "rate has three outputs");
         Assert (not Bad.Ok, "plain error propagates");
         Assert (not Corr.Ok, "correlation size is checked");
         Assert (not Neg.Ok, "bad std_dev");
         Assert (Edge.Ok, "edge of the range uses a one-sided difference");
      end Spot;
   begin
      Reference;
      Spot;
   end Checks;
   procedure Check_Long is new Checks (Long_Float, 1.0E-8);
begin
   Check_Long;
end Measured_Forms_Tests;
