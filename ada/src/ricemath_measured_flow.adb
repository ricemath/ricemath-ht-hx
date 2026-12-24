with Ricemath_Floats;

package body Ricemath_Measured_Flow is
   package Math is new Ricemath_Floats (Real);
   use Math;

   type Fn is (Counterflow, Parallel_Flow, Phase_Change);

   function Input_Name (F : Fn; I : Positive) return String
   is (if I = 1 then "ntu" else "cr");

   --  Value and the full gradient of the exponential formula (ntu, cr) of the counterflow
   --  relation; at cr = 1 the limit of the gradient.
   function Counter_Gradient (Ntu, Cr : Real) return Gradient is
      D : constant Real := 1.0 - Cr;
      S : constant Real := (1.0 + Ntu) * (1.0 + Ntu);
   begin
      if D = 0.0 then
         return [1.0 / S, -(Ntu * Ntu) / (2.0 * S), 0.0, 0.0];
      end if;
      declare
         E : constant Real := Exp (-(Ntu * D));
         Q : constant Real := (1.0 - Cr * E) * (1.0 - Cr * E);
      begin
         return
           [D * D * E / Q,
            E * (Ntu * (1.0 - Cr * E) + (1.0 - E) * (1.0 + Cr * Ntu)) / Q,
            0.0,
            0.0];
      end;
   end Counter_Gradient;

   function Parallel_Gradient (Ntu, Cr : Real) return Gradient is
      S : constant Real := 1.0 + Cr;
      E : constant Real := Exp (-(Ntu * S));
   begin
      return [E, Ntu * E / S - (1.0 - E) / (S * S), 0.0, 0.0];
   end Parallel_Gradient;

   function Join (A, B : String) return String
   is (if A = "" then B elsif B = "" then A else A & "; " & B);

   --  The checks and the propagation shared by the three functions.
   function Build
     (F     : Fn;
      Plain : Types.Result;
      X     : Gradient;
      U     : Gradient;
      N     : Positive;
      G     : Gradient;
      Corr  : Correlation) return Measured_Result
   is
      Bad  : constant Natural := Bad_Std_Dev (U, N);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;
      Kind : Note_Kind := None;
      Grad : Gradient := G;
      Sd   : Real;

      procedure Add (Text : String) is
         Joined : constant String := Join (Note (1 .. Last), Text);
      begin
         Last := Natural'Min (Joined'Length, Note'Last);
         Note (1 .. Last) := Joined (Joined'First .. Joined'First + Last - 1);
         Kind := Near_Limit;
      end Add;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      if Bad /= 0 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("std_dev", "std_dev of " & Input_Name (F, Bad) & " must be finite and at least 0"));
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid ("correlation", "must have one row and column per input"));
      end if;
      --  WARNING near_limit: nominal +/- 2 std_dev leaves the range of an input.
      for I in 1 .. N loop
         declare
            Lo : constant Real := X (I) - 2.0 * U (I);
            Hi : constant Real := X (I) + 2.0 * U (I);
         begin
            if Lo < 0.0 or else (I = 2 and then F /= Phase_Change and then Hi > 1.0 and then False)
            then
               Add ("near_limit: " & Input_Name (F, I) & " +/- 2 std_dev leaves its range");
            elsif I = 2 and then F = Counterflow and then Hi > 1.0 then
               Add ("near_limit: " & Input_Name (F, I) & " +/- 2 std_dev leaves its range");
            end if;
         end;
      end loop;
      Sd := Combined (G, U, N, Corr);
      --  SEAM at cr = 1 of the counterflow relation: a corner when the step is small.
      if F = Counterflow and then U (2) > 0.0 and then abs (1.0 - X (2)) <= 2.0 * U (2) then
         declare
            Side_B : constant Gradient := [1.0 / ((1.0 + X (1)) * (1.0 + X (1))), 0.0, 0.0, 0.0];
            Ub     : constant Real := Combined (Side_B, U, N, Corr);
            Ua     : constant Real := Sd;
            Big    : constant Real := Maximum (Ua, Ub);
            Left   : constant Types.Result :=
              Plain_Value (X (1), 1.0 - Epsilon);
            Step   : constant Real := abs (Left.Value - X (1) / (1.0 + X (1)));
         begin
            if Big > 0.0 then
               if Step > 0.01 * Big then
                  return Unavailable ("jump at cr = 1: step " & "larger than 0.01 std_dev");
               end if;
               if Ub > Ua then
                  Grad := Side_B;
               end if;
               Grad := [for I in Grad'Range => Grad (I) * ((Big + Step) / Big)];
               Sd := Big + Step;
               Add ("near_limit: corner at cr = 1");
            end if;
         end;
      end if;
      return Make (Plain.Value, Sd, Grad, Kind, Note (1 .. Last));
   end Build;
begin
   null;
end Ricemath_Measured_Flow;
