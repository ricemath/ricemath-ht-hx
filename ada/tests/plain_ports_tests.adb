with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support;
with Ricemath_Ht_Hx;
with Ricemath_Shell_Jx;
with Ricemath_Correction;
with Ricemath_Rating;
procedure Plain_Ports_Tests is
   --  Plain ports of the functions that had no plain Ada function: replay and error names.
   generic type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package F is new Fixture_Support (Real, Types);
      package J is new Ricemath_Shell_Jx (Real, Types);
      package C is new Ricemath_Correction (Real, Types);
      package R is new Ricemath_Rating (Real, Types);
      use Ricemath_Ht_Hx;

      function Call (Name : String; A, B : Real) return Types.Result is
      begin
         if Name = "shell_f_p" then return J.Shell_F_P (A, B);
         elsif Name = "shell_f_ntu1" then return J.Shell_F_Ntu1 (A, B);
         elsif Name = "shell_f_correction_factor" then return J.Shell_F_Correction_Factor (A, B);
         elsif Name = "shell_j_p" then return J.Shell_J_P (A, B);
         elsif Name = "shell_j_ntu1" then return J.Shell_J_Ntu1 (A, B);
         elsif Name = "shell_j_correction_factor" then return J.Shell_J_Correction_Factor (A, B);
         elsif Name = "shell_x_p" then return J.Shell_X_P (A, B);
         elsif Name = "shell_x_ntu1" then return J.Shell_X_Ntu1 (A, B);
         elsif Name = "shell_x_correction_factor" then return J.Shell_X_Correction_Factor (A, B);
         elsif Name = "shell_j2_p" then return J.Shell_J2_P (A, B);
         elsif Name = "shell_j2_ntu1" then return J.Shell_J2_Ntu1 (A, B);
         elsif Name = "shell_j2_correction_factor" then return J.Shell_J2_Correction_Factor (A, B);
         else raise Program_Error with Name; end if;
      end Call;

      --  Given the generated rows, when each port runs, then the value is inside the row bound.
      procedure Replay (Path : String) is
         T : constant F.Table := F.Read (Path);
         Count : Natural := 0;
      begin
         for Row of T.Rows loop
            declare
               Name : constant String := F.Get (T, Row, "function");
               O : constant Long_Float := F.Oracle (F.Get (T, Row, "o"));
               K : constant Long_Float := F.Oracle (F.Get (T, Row, "k"));
               Got : constant Types.Result :=
                 Call (Name, F.Number (F.Get (T, Row, "a1")), F.Number (F.Get (T, Row, "a2")));
            begin
               Assert (Got.Ok, Name & " line" & Row.Line'Image);
               Assert (abs (Long_Float (Got.Value) - O)
                       <= K * Long_Float (Real'Model_Epsilon) * (abs O + 1.0e-300),
                       Name & " bound, line" & Row.Line'Image);
               Count := Count + 1;
            end;
         end loop;
         Assert (Count > 100, "rows replayed");
      end Replay;

      procedure Errors is
         X : Types.Result := J.Shell_F_P (-1.0, 1.0);
      begin
         Assert (not X.Ok and then X.Failure.Kind = Invalid_Input and then Image (X.Failure.Name) = "ntu1", "ntu1");
         X := J.Shell_F_Ntu1 (0.5, -1.0);
         Assert (not X.Ok and then Image (X.Failure.Name) = "r", "r");
         X := J.Shell_J_Ntu1 (2.0, 1.0);
         Assert (not X.Ok and then Image (X.Failure.Name) = "p", "p");
         X := J.Shell_F_Ntu1 (0.9, 2.0);
         Assert (not X.Ok and then X.Failure.Kind = No_Value, "above largest");
         X := J.Shell_J2_P (51.0, 0.0);
         Assert (not X.Ok and then Image (X.Failure.Name) = "ntu1", "j2 limit");
         X := C.Crossflow_Both_Mixed_Correction_Factor (0.5, -1.0);
         Assert (not X.Ok and then Image (X.Failure.Name) = "r", "both mixed r");
         X := R.Ntu ((Kind => Crossflow_Both_Mixed), 0.5, 0.5);
         Assert (not X.Ok and then Image (X.Failure.Name) = "arrangement", "no inverse");
         X := R.Size_Ua ((Kind => Counterflow), 400.0, 300.0, 100.0, 200.0, -1.0);
         Assert (not X.Ok and then Image (X.Failure.Name) = "duty", "duty");
         X := R.Size_Ua ((Kind => Counterflow), 300.0, 300.0, 100.0, 200.0, 1.0);
         Assert (not X.Ok and then X.Failure.Kind = No_Value, "equal inlets");
      end Errors;

      --  Given a rating, when Size_Ua sizes its duty, then it returns the UA of the rating.
      procedure Round_Trip is
         Lay : constant Arrangement := (Kind => Counterflow);
         Q   : constant R.Rating_Result := R.Rate (Lay, 400.0, 300.0, 100.0, 200.0, 50.0);
         U   : Types.Result;
         Z   : R.Pair_Result;
      begin
         Assert (Q.Ok, "rate");
         U := R.Size_Ua (Lay, 400.0, 300.0, 100.0, 200.0, Q.Value.Duty);
         Assert (U.Ok and then abs (U.Value - 50.0) <= 1.0e-3, "size_ua");
         Z := R.Counterflow_Temperatures_At (400.0, 300.0, 100.0, 200.0, 50.0, 1.0);
         Assert (Z.Ok and then abs (Z.T_Hot - Q.Value.T_Hot_Out) <= 1.0e-3, "hot end");
         Z := R.Parallel_Flow_Temperatures_At (400.0, 300.0, 100.0, 200.0, 50.0, 0.0);
         Assert (Z.Ok and then Z.T_Hot = 400.0 and then Z.T_Cold = 300.0, "parallel inlet");
      end Round_Trip;

      procedure Both_Mixed is
         X : constant Types.Result := C.Crossflow_Both_Mixed_Correction_Factor (0.0, 0.5);
      begin
         Assert (X.Ok and then X.Value = 1.0, "p=0");
      end Both_Mixed;

      procedure Run is
      begin
         if Real'Machine_Mantissa > 24 then
            Replay ("../tests/data/shell_f_h.tsv");
            Replay ("../tests/data/shell_j_x.tsv");
         end if;
         Errors; Round_Trip; Both_Mixed;
      end Run;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
begin
   F64.Run; F32.Run;
end Plain_Ports_Tests;
