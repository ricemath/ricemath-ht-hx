with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Flow;
with Ricemath_Ht_Hx;
with Ricemath_Rating;

package body Hx_Example is

   package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
   package Flow is new Ricemath_Flow (Long_Float, Types);
   package Rating is new Ricemath_Rating (Long_Float, Types);

   LF : constant Character := ASCII.LF;

   --  A number with six digits after the point.
   function Fixed (V : Long_Float) return String is
      Buffer : String (1 .. 32);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fixed;

   function Run return String is
      Layout : constant Ricemath_Ht_Hx.Arrangement :=
        (Kind => Ricemath_Ht_Hx.Counterflow);
      --  Inlet temperatures in degrees C, heat capacity rates and UA in W/K.
      Rated  : constant Rating.Rating_Result :=
        Rating.Rate (Layout, 100.0, 20.0, 2.0, 3.0, 4.0);
      --  A negative NTU is outside the domain of the function.
      Bad    : constant Types.Result := Flow.Counterflow_Effectiveness (-1.0, 0.5);
      Text   : String (1 .. 400);
      Last   : Natural := 0;

      procedure Add (Line : String) is
      begin
         Text (Last + 1 .. Last + Line'Length + 1) := Line & LF;
         Last := Last + Line'Length + 1;
      end Add;
   begin
      if Rated.Ok then
         Add
           ("duty " & Fixed (Rated.Value.Duty)
            & " W, hot outlet " & Fixed (Rated.Value.T_Hot_Out)
            & " C, cold outlet " & Fixed (Rated.Value.T_Cold_Out) & " C");
      else
         Add ("error: " & Ricemath_Ht_Hx.Message (Rated.Failure));
      end if;
      if Bad.Ok then
         Add ("no error");
      else
         Add ("error: " & Ricemath_Ht_Hx.Message (Bad.Failure));
      end if;
      return Text (1 .. Last);
   end Run;

end Hx_Example;
