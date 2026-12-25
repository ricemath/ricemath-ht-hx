with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Flow;
with Ricemath_Ht_Hx;
with Ricemath_Measured;
with Ricemath_Measured_Flow;

procedure Hx_Uncertain_Example_Main is
   package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
   package Plain is new Ricemath_Flow (Long_Float, Types);
   package Meas is new Ricemath_Measured (Long_Float);
   package Uncert is new Ricemath_Measured_Flow (Long_Float, Types, Plain, Meas);

   --  A number with six digits after the point.
   function Fixed (V : Long_Float) return String is
      Buffer : String (1 .. 32);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fixed;

   P : constant Types.Result := Plain.Counterflow_Effectiveness (2.0, 0.3);
   U : constant Meas.Measured_Result :=
     Uncert.Counterflow_Effectiveness ((2.0, 0.02), (0.3, 0.01));
begin
   if P.Ok then
      Ada.Text_IO.Put_Line ("plain " & Fixed (P.Value));
   end if;
   if U.Ok then
      Ada.Text_IO.Put_Line
        ("uncertain " & Fixed (Meas.Value (U)) & " +/- " & Fixed (U.Std_Dev));
   end if;
end Hx_Uncertain_Example_Main;
