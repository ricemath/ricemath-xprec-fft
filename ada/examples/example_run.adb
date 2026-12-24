with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Double_Doubles;
with Ricemath_Xprec_Fft.Turn;

package body Example_Run is

   package D is new Ricemath_Xprec_Fft.Double_Doubles (Long_Float);
   package Tu is new Ricemath_Xprec_Fft.Turn (D);

   procedure Show (Name : String; Value : Long_Float);

   procedure Show (Name : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & " = ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 10, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;

   procedure Run is
      Good : constant Tu.Unit_Result := Tu.Unit (1, 8);
      Bad  : constant Tu.Unit_Result := Tu.Unit (1, 0);
   begin
      if Good.Failed then
         Ada.Text_IO.Put_Line ("error: " & Ricemath_Xprec_Fft.Message (Good.Err));
      else
         Show ("cos", Good.Value.Re.Hi);
         Show ("sin", Good.Value.Im.Hi);
      end if;
      if Bad.Failed then
         Ada.Text_IO.Put_Line ("error: " & Ricemath_Xprec_Fft.Message (Bad.Err));
      end if;
   end Run;

end Example_Run;
