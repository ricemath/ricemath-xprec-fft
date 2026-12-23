package Ricemath_Xprec_Fft
  with SPARK_Mode => On, Pure
is
   --  Errors are values, not exceptions.

   Version : constant String := "0.0.0";
   --  Same as the version in Cargo.toml.

   Max_Name : constant := 64;
   subtype Name_Length is Natural range 0 .. Max_Name;

   type Text is record
      Length : Name_Length := 0;
      Data   : String (1 .. Max_Name) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   is (Length => S'Length,
       Data   =>
         [for I in 1 .. Max_Name =>
            (if I <= S'Length then S (S'First + I - 1) else ' ')])
   with Pre => S'Length <= Max_Name and then S'Last < Integer'Last;

   function To_String (T : Text) return String
   is (T.Data (1 .. T.Length));

   type Error_Kind is (Invalid_Input, Length, Overflow, Write);

   type Error (Kind : Error_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name   : Text;
            Input_Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   function Img (N : Natural) return String
   is (Natural'Image (N) (2 .. Natural'Image (N)'Last));

   function Message (E : Error) return String
   is (case E.Kind is
         when Invalid_Input =>
           To_String (E.Input_Name) & ": " & To_String (E.Input_Reason),
         when Length        =>
           To_String (E.Length_Name)
           & ": length "
           & Img (E.Found)
           & ", expected "
           & Img (E.Expected),
         when Overflow      =>
           To_String (E.Function_Name) & ": the value does not fit",
         when Write         => "the writer reported an error");
   --  The text of the Rust Display of the same error.
end Ricemath_Xprec_Fft;
