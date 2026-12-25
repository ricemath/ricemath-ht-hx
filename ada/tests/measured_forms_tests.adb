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
            Pos : Natural := K'First;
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
            pragma Unreferenced (Pos);
            return K (First .. K'Last);
         end Parts;
         Fn   : constant String := Parts (Key, 2);
         Tag  : constant String := Parts (Key, 3);
         Cnt  : constant Natural := (if Tag in "1" | "2" | "3" | "4" then Natural'Value (Tag) else 1);
         Lay  : constant Ricemath_Ht_Hx.Arrangement :=
           (if Tag = "shell2" then (Kind => Ricemath_Ht_Hx.Shell_Tube, Shell_Passes => 2)
            elsif Tag = "crossflow_unmixed" then (Kind => Ricemath_Ht_Hx.Crossflow_Unmixed)
            else Layout_Counter);
         N    : constant St.Plain.Count := St.Plain.Count (Cnt);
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

      --  Given each reference row of a new form, the gradient agrees; the output is the last
      --  field of the key (hot, cold, duty, t_hot_out, t_cold_out), else the only output.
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
            begin
               if (P3 and then Key (Key'First + 3 .. Key'First + 12) /= "counterflo"
                   and then Key (Key'First + 3 .. Key'First + 12) /= "parallel_f"
                   and then Key (Key'First + 3 .. Key'First + 12) /= "phase_chan")
                 or else Key (Key'First .. Key'First + 1) = "cr"
                 or else Key in "counterflow_temperatures_at" | "x"
                 or else (P3 and then Key (Key'First + 3 .. Key'First + 8) = "counte"
                          and then Key (Key'First + 3 .. Key'First + 28) = "counterflow_temperatures_at")
                 or else (P3 and then Key (Key'First + 3 .. Key'First + 12) = "parallel_f"
                          and then Key'Length > 33)
               then
                  declare
                     Xs    : constant Reals :=
                       (if P3 then Split (Line (T1 + 1 .. T2 - 1))
                        else Split (Line (T1 + 1 .. T2 - 1) & "," & Line (T2 + 1 .. T3 - 1)));
                     Wants : constant Reals :=
                       (if P3 then Split (Line (T2 + 1 .. (if T3 = 0 then Line'Last else T3 - 1)))
                        else Split (Line (Ada.Strings.Fixed.Index (Line, Tab, T3 + 1) + 1 .. Line'Last) & ""));
                     Name  : constant String := (if P3 then Key (Key'First + 3 .. Key'Last) else Key);
                     Out_I : constant Positive :=
                       (if Name'Length >= 5 and then Name (Name'Last - 3 .. Name'Last) in ":cold" | "t_cold_out"
                        then 2 else 1);
                     R     : constant Measured_Results := Run ("p3:" & Name, Xs);
                  begin
                     if R'Length > 0 then
                        Assert (R (1).Ok, "form ok " & Key);
                        for I in Wants'Range loop
                           if R (Out_I).Ok and then I <= Meas.Max_Inputs then
                              Assert (Near (R (Out_I).Grad (I), Wants (I)), "gradient " & Key);
                           end if;
                        end loop;
                        Seen := Seen + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen > 0, "rows replayed");
      end Reference;
   begin
      Reference;
   end Checks;
   procedure Check_Long is new Checks (Long_Float, 1.0E-8);
begin
   Check_Long;
end Measured_Forms_Tests;
