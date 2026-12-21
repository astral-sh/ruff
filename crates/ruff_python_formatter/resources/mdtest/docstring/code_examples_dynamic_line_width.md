# Dynamic line width in docstrings

```toml
docstring-code = "enabled"
docstring-code-line-width = "dynamic"

[[case]]
name = "four-spaces"
indent-style = "space"
indent-width = 4

[[case]]
name = "two-spaces"
indent-style = "space"
indent-width = 2

[[case]]
name = "tabs"
indent-style = "tab"
indent-width = 4

[[case]]
name = "wide-tabs"
indent-style = "tab"
indent-width = 8
```

The width available to a code example depends on where it starts in the formatted file. The
surrounding indentation takes up part of the configured line width.

## Indentation of the surrounding code

The `print` call is nested inside a class and two functions. Including the indentation of the
docstring, the line takes exactly 88 columns with four-space indents. With eight-column tabs we
have to split the arguments.

````py
def simple():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )
    ```

    Done.
    """
    pass
````

````py {data-mdtest="snapshot"}
# --- four-spaces
def simple():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)
    ```

    Done.
    """
    pass

# --- two-spaces
def simple():
  """
  First line.

  ```py
  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)
  ```

  Done.
  """
  pass

# --- tabs
def simple():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)
	```

	Done.
	"""
	pass

# --- wide-tabs
def simple():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)
	```

	Done.
	"""
	pass
````

After we leave a nested definition, the next definition at the same level should have the same
space available. Repeating the definitions makes an error in tracking the indentation visible.

````py
def repeated():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )


    class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )

            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5
            self.x = doit( 5 )
    ```

    Done.
    """
    pass
````

````py {data-mdtest="snapshot"}
# --- four-spaces
def repeated():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)


    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)

            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)
    ```

    Done.
    """
    pass

# --- two-spaces
def repeated():
  """
  First line.

  ```py
  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)


  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)

      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)
  ```

  Done.
  """
  pass

# --- tabs
def repeated():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)


	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)
	```

	Done.
	"""
	pass

# --- wide-tabs
def repeated():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)


	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)

	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)
	```

	Done.
	"""
	pass
````

One extra character in the last argument brings the line to 89 columns with four-space
indentation, so the call now wraps.

````py
def barely_exceeds_limit():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
        def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
                # For 4 space indents, this is 89 columns, which is one
                # more than the limit. Therefore, it should get wrapped for
                # indent_width >= 4.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678)
                return 5
            self.x = doit( 5 )
    ```

    Done.
    """
    pass
````

````py {data-mdtest="snapshot"}
# --- four-spaces
def barely_exceeds_limit():
    """
    First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is 89 columns, which is one
                # more than the limit. Therefore, it should get wrapped for
                # indent_width >= 4.
                print(
                    abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678
                )
                return 5

            self.x = doit(5)
    ```

    Done.
    """
    pass

# --- two-spaces
def barely_exceeds_limit():
  """
  First line.

  ```py
  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is 89 columns, which is one
        # more than the limit. Therefore, it should get wrapped for
        # indent_width >= 4.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678)
        return 5

      self.x = doit(5)
  ```

  Done.
  """
  pass

# --- tabs
def barely_exceeds_limit():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is 89 columns, which is one
	            # more than the limit. Therefore, it should get wrapped for
	            # indent_width >= 4.
	            print(
	                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678
	            )
	            return 5

	        self.x = doit(5)
	```

	Done.
	"""
	pass

# --- wide-tabs
def barely_exceeds_limit():
	"""
	First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is 89 columns, which is one
	                        # more than the limit. Therefore, it should get wrapped for
	                        # indent_width >= 4.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a5678,
	                        )
	                        return 5

	                self.x = doit(5)
	```

	Done.
	"""
	pass
````

The width that matters is the width *after* we fix the indentation. The `print` line starts out
at 84 columns. Adding four spaces brings it right up to the limit.

````py
def unindented():
    """
    First line.

```py
class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
    def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
        def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            # For 4 space indents, this is just one character shy of
            # tripping the default line width of 88. So it should not be
            # wrapped.
            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
            return 5
        self.x = doit( 5 )
```

    Done.
    """
    pass
````

````py {data-mdtest="snapshot"}
# --- four-spaces
def unindented():
    """
        First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is just one character shy of
                # tripping the default line width of 88. So it should not be
                # wrapped.
                print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
                return 5

            self.x = doit(5)
    ```

        Done.
    """
    pass

# --- two-spaces
def unindented():
  """
      First line.

  ```py
  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is just one character shy of
        # tripping the default line width of 88. So it should not be
        # wrapped.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
        return 5

      self.x = doit(5)
  ```

      Done.
  """
  pass

# --- tabs
def unindented():
	"""
	    First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is just one character shy of
	            # tripping the default line width of 88. So it should not be
	            # wrapped.
	            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a567)
	            return 5

	        self.x = doit(5)
	```

	    Done.
	"""
	pass

# --- wide-tabs
def unindented():
	"""
	    First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is just one character shy of
	                        # tripping the default line width of 88. So it should not be
	                        # wrapped.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a567,
	                        )
	                        return 5

	                self.x = doit(5)
	```

	    Done.
	"""
	pass
````

This time the line starts out at 85 columns. It only needs to wrap once we account for the four
missing spaces.

````py
def unindented_barely_exceeds_limit():
    """
    First line.

```py
class Abcdefghijklmopqrstuvwxyz(Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5):
    def abcdefghijklmnopqrstuvwxyz(self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
        def abcdefghijklmnopqrstuvwxyz(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4):
            # For 4 space indents, this is 89 columns, which is one
            # more than the limit. Therefore, it should get wrapped for
            # indent_width >= 4.
            print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678)
            return 5
        self.x = doit( 5 )
```

    Done.
    """
    pass
````

````py {data-mdtest="snapshot"}
# --- four-spaces
def unindented_barely_exceeds_limit():
    """
        First line.

    ```py
    class Abcdefghijklmopqrstuvwxyz(
        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
    ):
        def abcdefghijklmnopqrstuvwxyz(
            self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
        ):
            def abcdefghijklmnopqrstuvwxyz(
                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
            ):
                # For 4 space indents, this is 89 columns, which is one
                # more than the limit. Therefore, it should get wrapped for
                # indent_width >= 4.
                print(
                    abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678
                )
                return 5

            self.x = doit(5)
    ```

        Done.
    """
    pass

# --- two-spaces
def unindented_barely_exceeds_limit():
  """
      First line.

  ```py
  class Abcdefghijklmopqrstuvwxyz(
    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
  ):
    def abcdefghijklmnopqrstuvwxyz(
      self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
    ):
      def abcdefghijklmnopqrstuvwxyz(
        abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
      ):
        # For 4 space indents, this is 89 columns, which is one
        # more than the limit. Therefore, it should get wrapped for
        # indent_width >= 4.
        print(abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678)
        return 5

      self.x = doit(5)
  ```

      Done.
  """
  pass

# --- tabs
def unindented_barely_exceeds_limit():
	"""
	    First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	    Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	    def abcdefghijklmnopqrstuvwxyz(
	        self, abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	    ):
	        def abcdefghijklmnopqrstuvwxyz(
	            abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4
	        ):
	            # For 4 space indents, this is 89 columns, which is one
	            # more than the limit. Therefore, it should get wrapped for
	            # indent_width >= 4.
	            print(
	                abc, ddef, ghi, jkl, mno, pqr, stu, vwx, yz, a1, a2, a3, a4, a5678
	            )
	            return 5

	        self.x = doit(5)
	```

	    Done.
	"""
	pass

# --- wide-tabs
def unindented_barely_exceeds_limit():
	"""
	    First line.

	```py
	class Abcdefghijklmopqrstuvwxyz(
	        Abc, Def, Ghi, Jkl, Mno, Pqr, Stu, Vwx, Yz, A1, A2, A3, A4, A5
	):
	        def abcdefghijklmnopqrstuvwxyz(
	                self,
	                abc,
	                ddef,
	                ghi,
	                jkl,
	                mno,
	                pqr,
	                stu,
	                vwx,
	                yz,
	                a1,
	                a2,
	                a3,
	                a4,
	        ):
	                def abcdefghijklmnopqrstuvwxyz(
	                        abc,
	                        ddef,
	                        ghi,
	                        jkl,
	                        mno,
	                        pqr,
	                        stu,
	                        vwx,
	                        yz,
	                        a1,
	                        a2,
	                        a3,
	                        a4,
	                ):
	                        # For 4 space indents, this is 89 columns, which is one
	                        # more than the limit. Therefore, it should get wrapped for
	                        # indent_width >= 4.
	                        print(
	                                abc,
	                                ddef,
	                                ghi,
	                                jkl,
	                                mno,
	                                pqr,
	                                stu,
	                                vwx,
	                                yz,
	                                a1,
	                                a2,
	                                a3,
	                                a4,
	                                a5678,
	                        )
	                        return 5

	                self.x = doit(5)
	```

	    Done.
	"""
	pass
````

## Doctest prompts

Both `>>> ` and `... ` take up four columns
([#9126](https://github.com/astral-sh/ruff/issues/9126)).

```py
def doctest_extra_indent1():
    """
    Docstring example containing a class.

    Examples
    --------
    >>> @pl.api.register_dataframe_namespace("split")
    ... class SplitFrame:
    ...     def __init__(self, df: pl.DataFrame):
    ...         self._df = df
    ...
    ...     def by_first_letter_of_column_values(self, col: str) -> list[pl.DataFrame]:
    ...         return [
    ...             self._df.filter(pl.col(col).str.starts_with(c))
    ...             for c in sorted(
    ...                 set(df.select(pl.col(col).str.slice(0, 1)).to_series())
    ...             )
    ...         ]
    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces (preview)
def doctest_extra_indent1():
    """
    Docstring example containing a class.

    Examples
    --------
    >>> @pl.api.register_dataframe_namespace("split")
    ... class SplitFrame:
    ...     def __init__(self, df: pl.DataFrame):
    ...         self._df = df
    ...
    ...     def by_first_letter_of_column_values(self, col: str) -> list[pl.DataFrame]:
    ...         return [
    ...             self._df.filter(pl.col(col).str.starts_with(c))
    ...             for c in (
    ...                 sorted(set(df.select(pl.col(col).str.slice(0, 1)).to_series()))
    ...             )
    ...         ]
    """

# --- two-spaces
def doctest_extra_indent1():
  """
  Docstring example containing a class.

  Examples
  --------
  >>> @pl.api.register_dataframe_namespace("split")
  ... class SplitFrame:
  ...   def __init__(self, df: pl.DataFrame):
  ...     self._df = df
  ...
  ...   def by_first_letter_of_column_values(self, col: str) -> list[pl.DataFrame]:
  ...     return [
  ...       self._df.filter(pl.col(col).str.starts_with(c))
  ...       for c in sorted(set(df.select(pl.col(col).str.slice(0, 1)).to_series()))
  ...     ]
  """

# --- tabs (stable)
def doctest_extra_indent1():
	"""
	Docstring example containing a class.

	Examples
	--------
	>>> @pl.api.register_dataframe_namespace("split")
	... class SplitFrame:
	...     def __init__(self, df: pl.DataFrame):
	...         self._df = df
	...
	...     def by_first_letter_of_column_values(self, col: str) -> list[pl.DataFrame]:
	...         return [
	...             self._df.filter(pl.col(col).str.starts_with(c))
	...             for c in sorted(
	...                 set(df.select(pl.col(col).str.slice(0, 1)).to_series())
	...             )
	...         ]
	"""

# --- tabs (preview)
def doctest_extra_indent1():
	"""
	Docstring example containing a class.

	Examples
	--------
	>>> @pl.api.register_dataframe_namespace("split")
	... class SplitFrame:
	...     def __init__(self, df: pl.DataFrame):
	...         self._df = df
	...
	...     def by_first_letter_of_column_values(self, col: str) -> list[pl.DataFrame]:
	...         return [
	...             self._df.filter(pl.col(col).str.starts_with(c))
	...             for c in (
	...                 sorted(set(df.select(pl.col(col).str.slice(0, 1)).to_series()))
	...             )
	...         ]
	"""

# --- wide-tabs
def doctest_extra_indent1():
	"""
	Docstring example containing a class.

	Examples
	--------
	>>> @pl.api.register_dataframe_namespace("split")
	... class SplitFrame:
	...         def __init__(self, df: pl.DataFrame):
	...                 self._df = df
	...
	...         def by_first_letter_of_column_values(
	...                 self, col: str
	...         ) -> list[pl.DataFrame]:
	...                 return [
	...                         self._df.filter(pl.col(col).str.starts_with(c))
	...                         for c in sorted(
	...                                 set(
	...                                         df.select(
	...                                                 pl.col(col).str.slice(0, 1)
	...                                         ).to_series()
	...                                 )
	...                         )
	...                 ]
	"""
```

With two-space indentation the entire `DataFrame` call fits on the prompt line. With four
spaces, stable puts the dictionary on one continuation line. Preview keeps the opening brace
beside `DataFrame(` and gives each entry its own line.

```py
class DoctestExtraIndent2:
    def example2():
        """
        Regular docstring of class method.

        Examples
        --------
        >>> df = pl.DataFrame(
        ...     {"foo": [1, 2, 3], "bar": [6, 7, 8], "ham": ["a", "b", "c"]}
        ... )
        """
```

```py {data-mdtest="snapshot"}
# --- four-spaces (preview)
class DoctestExtraIndent2:
    def example2():
        """
        Regular docstring of class method.

        Examples
        --------
        >>> df = pl.DataFrame({
        ...     "foo": [1, 2, 3],
        ...     "bar": [6, 7, 8],
        ...     "ham": ["a", "b", "c"],
        ... })
        """

# --- two-spaces
class DoctestExtraIndent2:
  def example2():
    """
    Regular docstring of class method.

    Examples
    --------
    >>> df = pl.DataFrame({"foo": [1, 2, 3], "bar": [6, 7, 8], "ham": ["a", "b", "c"]})
    """

# --- tabs (stable)
class DoctestExtraIndent2:
	def example2():
		"""
		Regular docstring of class method.

		Examples
		--------
		>>> df = pl.DataFrame(
		...     {"foo": [1, 2, 3], "bar": [6, 7, 8], "ham": ["a", "b", "c"]}
		... )
		"""

# --- tabs (preview)
class DoctestExtraIndent2:
	def example2():
		"""
		Regular docstring of class method.

		Examples
		--------
		>>> df = pl.DataFrame({
		...     "foo": [1, 2, 3],
		...     "bar": [6, 7, 8],
		...     "ham": ["a", "b", "c"],
		... })
		"""

# --- wide-tabs (stable)
class DoctestExtraIndent2:
	def example2():
		"""
		Regular docstring of class method.

		Examples
		--------
		>>> df = pl.DataFrame(
		...         {"foo": [1, 2, 3], "bar": [6, 7, 8], "ham": ["a", "b", "c"]}
		... )
		"""

# --- wide-tabs (preview)
class DoctestExtraIndent2:
	def example2():
		"""
		Regular docstring of class method.

		Examples
		--------
		>>> df = pl.DataFrame({
		...         "foo": [1, 2, 3],
		...         "bar": [6, 7, 8],
		...         "ham": ["a", "b", "c"],
		... })
		"""
```

With two-space indentation the prompt, call and trailing doctest comment take exactly 88
columns. With four spaces they would take 90, so we split the call and keep the comment after
the closing parenthesis.

```py
def doctest_extra_indent3():
    """
    Pragma comment.

    Examples
    --------
    >>> af1, af2, af3 = pl.align_frames(
    ...     df1, df2, df3, on="dt"
    ... )  # doctest: +IGNORE_RESULT
    """
```

```py {data-mdtest="snapshot"}
# --- two-spaces
def doctest_extra_indent3():
  """
  Pragma comment.

  Examples
  --------
  >>> af1, af2, af3 = pl.align_frames(df1, df2, df3, on="dt")  # doctest: +IGNORE_RESULT
  """

# --- tabs
def doctest_extra_indent3():
	"""
	Pragma comment.

	Examples
	--------
	>>> af1, af2, af3 = pl.align_frames(
	...     df1, df2, df3, on="dt"
	... )  # doctest: +IGNORE_RESULT
	"""

# --- wide-tabs
def doctest_extra_indent3():
	"""
	Pragma comment.

	Examples
	--------
	>>> af1, af2, af3 = pl.align_frames(
	...         df1, df2, df3, on="dt"
	... )  # doctest: +IGNORE_RESULT
	"""
```

## Indentation inside the docstring

The prompt starts four spaces to the right of `Example:`. With four-space indentation, the
79-column call reaches column 91. [Ignoring those extra four
spaces](https://github.com/astral-sh/ruff/issues/13358) would make it look as if the call fit.

```py
def length_doctest():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:
        >>> length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20])
        20
    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def length_doctest():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:
        >>> length(
        ...     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
        ... )
        20
    """

# --- four-spaces (preview)
def length_doctest():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:
        >>> length([
        ...     1,
        ...     2,
        ...     3,
        ...     4,
        ...     5,
        ...     6,
        ...     7,
        ...     8,
        ...     9,
        ...     10,
        ...     11,
        ...     12,
        ...     13,
        ...     14,
        ...     15,
        ...     16,
        ...     17,
        ...     18,
        ...     19,
        ...     20,
        ... ])
        20
    """

# --- two-spaces (stable)
def length_doctest():
  """Get the length of the given list of numbers.

  Args:
      numbers: List of numbers.

  Returns:
      Integer length of the list of numbers.

  Example:
      >>> length(
      ...   [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
      ... )
      20
  """

# --- two-spaces (preview)
def length_doctest():
  """Get the length of the given list of numbers.

  Args:
      numbers: List of numbers.

  Returns:
      Integer length of the list of numbers.

  Example:
      >>> length([
      ...   1,
      ...   2,
      ...   3,
      ...   4,
      ...   5,
      ...   6,
      ...   7,
      ...   8,
      ...   9,
      ...   10,
      ...   11,
      ...   12,
      ...   13,
      ...   14,
      ...   15,
      ...   16,
      ...   17,
      ...   18,
      ...   19,
      ...   20,
      ... ])
      20
  """

# --- tabs (stable)
def length_doctest():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:
	    >>> length(
	    ...     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
	    ... )
	    20
	"""

# --- tabs (preview)
def length_doctest():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:
	    >>> length([
	    ...     1,
	    ...     2,
	    ...     3,
	    ...     4,
	    ...     5,
	    ...     6,
	    ...     7,
	    ...     8,
	    ...     9,
	    ...     10,
	    ...     11,
	    ...     12,
	    ...     13,
	    ...     14,
	    ...     15,
	    ...     16,
	    ...     17,
	    ...     18,
	    ...     19,
	    ...     20,
	    ... ])
	    20
	"""

# --- wide-tabs (stable)
def length_doctest():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:
	    >>> length(
	    ...         [
	    ...                 1,
	    ...                 2,
	    ...                 3,
	    ...                 4,
	    ...                 5,
	    ...                 6,
	    ...                 7,
	    ...                 8,
	    ...                 9,
	    ...                 10,
	    ...                 11,
	    ...                 12,
	    ...                 13,
	    ...                 14,
	    ...                 15,
	    ...                 16,
	    ...                 17,
	    ...                 18,
	    ...                 19,
	    ...                 20,
	    ...         ]
	    ... )
	    20
	"""

# --- wide-tabs (preview)
def length_doctest():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:
	    >>> length([
	    ...         1,
	    ...         2,
	    ...         3,
	    ...         4,
	    ...         5,
	    ...         6,
	    ...         7,
	    ...         8,
	    ...         9,
	    ...         10,
	    ...         11,
	    ...         12,
	    ...         13,
	    ...         14,
	    ...         15,
	    ...         16,
	    ...         17,
	    ...         18,
	    ...         19,
	    ...         20,
	    ... ])
	    20
	"""
```

`Example` is indented less than the other headings. Its indentation determines how much we strip
from every line, leaving four spaces before the prompt that still count against the line width.

```py
def length_doctest_underindent():
    """Get the length of the given list of numbers.

        Args:
            numbers: List of numbers.

        Returns:
            Integer length of the list of numbers.

    Example:
        >>> length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20])
        20
    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def length_doctest_underindent():
    """Get the length of the given list of numbers.

        Args:
            numbers: List of numbers.

        Returns:
            Integer length of the list of numbers.

    Example:
        >>> length(
        ...     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
        ... )
        20
    """

# --- four-spaces (preview)
def length_doctest_underindent():
    """Get the length of the given list of numbers.

        Args:
            numbers: List of numbers.

        Returns:
            Integer length of the list of numbers.

    Example:
        >>> length([
        ...     1,
        ...     2,
        ...     3,
        ...     4,
        ...     5,
        ...     6,
        ...     7,
        ...     8,
        ...     9,
        ...     10,
        ...     11,
        ...     12,
        ...     13,
        ...     14,
        ...     15,
        ...     16,
        ...     17,
        ...     18,
        ...     19,
        ...     20,
        ... ])
        20
    """

# --- two-spaces (stable)
def length_doctest_underindent():
  """Get the length of the given list of numbers.

      Args:
          numbers: List of numbers.

      Returns:
          Integer length of the list of numbers.

  Example:
      >>> length(
      ...   [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
      ... )
      20
  """

# --- two-spaces (preview)
def length_doctest_underindent():
  """Get the length of the given list of numbers.

      Args:
          numbers: List of numbers.

      Returns:
          Integer length of the list of numbers.

  Example:
      >>> length([
      ...   1,
      ...   2,
      ...   3,
      ...   4,
      ...   5,
      ...   6,
      ...   7,
      ...   8,
      ...   9,
      ...   10,
      ...   11,
      ...   12,
      ...   13,
      ...   14,
      ...   15,
      ...   16,
      ...   17,
      ...   18,
      ...   19,
      ...   20,
      ... ])
      20
  """

# --- tabs (stable)
def length_doctest_underindent():
	"""Get the length of the given list of numbers.

	    Args:
	        numbers: List of numbers.

	    Returns:
	        Integer length of the list of numbers.

	Example:
	    >>> length(
	    ...     [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
	    ... )
	    20
	"""

# --- tabs (preview)
def length_doctest_underindent():
	"""Get the length of the given list of numbers.

	    Args:
	        numbers: List of numbers.

	    Returns:
	        Integer length of the list of numbers.

	Example:
	    >>> length([
	    ...     1,
	    ...     2,
	    ...     3,
	    ...     4,
	    ...     5,
	    ...     6,
	    ...     7,
	    ...     8,
	    ...     9,
	    ...     10,
	    ...     11,
	    ...     12,
	    ...     13,
	    ...     14,
	    ...     15,
	    ...     16,
	    ...     17,
	    ...     18,
	    ...     19,
	    ...     20,
	    ... ])
	    20
	"""

# --- wide-tabs (stable)
def length_doctest_underindent():
	"""Get the length of the given list of numbers.

	    Args:
	        numbers: List of numbers.

	    Returns:
	        Integer length of the list of numbers.

	Example:
	    >>> length(
	    ...         [
	    ...                 1,
	    ...                 2,
	    ...                 3,
	    ...                 4,
	    ...                 5,
	    ...                 6,
	    ...                 7,
	    ...                 8,
	    ...                 9,
	    ...                 10,
	    ...                 11,
	    ...                 12,
	    ...                 13,
	    ...                 14,
	    ...                 15,
	    ...                 16,
	    ...                 17,
	    ...                 18,
	    ...                 19,
	    ...                 20,
	    ...         ]
	    ... )
	    20
	"""

# --- wide-tabs (preview)
def length_doctest_underindent():
	"""Get the length of the given list of numbers.

	    Args:
	        numbers: List of numbers.

	    Returns:
	        Integer length of the list of numbers.

	Example:
	    >>> length([
	    ...         1,
	    ...         2,
	    ...         3,
	    ...         4,
	    ...         5,
	    ...         6,
	    ...         7,
	    ...         8,
	    ...         9,
	    ...         10,
	    ...         11,
	    ...         12,
	    ...         13,
	    ...         14,
	    ...         15,
	    ...         16,
	    ...         17,
	    ...         18,
	    ...         19,
	    ...         20,
	    ... ])
	    20
	"""
```

The fenced example has no doctest prompt. Adding `, 21` uses the four columns the prompt would
take, so with four-space indentation the call still reaches column 91 and has to wrap.

````py
def length_markdown():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:

        ```
        length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21])
        ```
    """
````

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def length_markdown():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:

        ```
        length(
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
        )
        ```
    """

# --- four-spaces (preview)
def length_markdown():
    """Get the length of the given list of numbers.

    Args:
        numbers: List of numbers.

    Returns:
        Integer length of the list of numbers.

    Example:

        ```
        length([
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            19,
            20,
            21,
        ])
        ```
    """

# --- two-spaces (stable)
def length_markdown():
  """Get the length of the given list of numbers.

  Args:
      numbers: List of numbers.

  Returns:
      Integer length of the list of numbers.

  Example:

      ```
      length(
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
      )
      ```
  """

# --- two-spaces (preview)
def length_markdown():
  """Get the length of the given list of numbers.

  Args:
      numbers: List of numbers.

  Returns:
      Integer length of the list of numbers.

  Example:

      ```
      length([
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        15,
        16,
        17,
        18,
        19,
        20,
        21,
      ])
      ```
  """

# --- tabs (stable)
def length_markdown():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:

	    ```
	    length(
	        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
	    )
	    ```
	"""

# --- tabs (preview)
def length_markdown():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:

	    ```
	    length([
	        1,
	        2,
	        3,
	        4,
	        5,
	        6,
	        7,
	        8,
	        9,
	        10,
	        11,
	        12,
	        13,
	        14,
	        15,
	        16,
	        17,
	        18,
	        19,
	        20,
	        21,
	    ])
	    ```
	"""

# --- wide-tabs (stable)
def length_markdown():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:

	    ```
	    length(
	            [
	                    1,
	                    2,
	                    3,
	                    4,
	                    5,
	                    6,
	                    7,
	                    8,
	                    9,
	                    10,
	                    11,
	                    12,
	                    13,
	                    14,
	                    15,
	                    16,
	                    17,
	                    18,
	                    19,
	                    20,
	                    21,
	            ]
	    )
	    ```
	"""

# --- wide-tabs (preview)
def length_markdown():
	"""Get the length of the given list of numbers.

	Args:
	    numbers: List of numbers.

	Returns:
	    Integer length of the list of numbers.

	Example:

	    ```
	    length([
	            1,
	            2,
	            3,
	            4,
	            5,
	            6,
	            7,
	            8,
	            9,
	            10,
	            11,
	            12,
	            13,
	            14,
	            15,
	            16,
	            17,
	            18,
	            19,
	            20,
	            21,
	    ])
	    ```
	"""
```

The four spaces that put the call inside the literal block count against the line width, just
like the indentation inside the Markdown fence.

```py
def length_rst():
    """
    Do cool stuff::

        length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21])
    """
    pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def length_rst():
    """
    Do cool stuff::

        length(
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
        )
    """
    pass

# --- four-spaces (preview)
def length_rst():
    """
    Do cool stuff::

        length([
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            19,
            20,
            21,
        ])
    """
    pass

# --- two-spaces (stable)
def length_rst():
  """
  Do cool stuff::

      length(
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
      )
  """
  pass

# --- two-spaces (preview)
def length_rst():
  """
  Do cool stuff::

      length([
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        15,
        16,
        17,
        18,
        19,
        20,
        21,
      ])
  """
  pass

# --- tabs (stable)
def length_rst():
	"""
	Do cool stuff::

	    length(
	        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
	    )
	"""
	pass

# --- tabs (preview)
def length_rst():
	"""
	Do cool stuff::

	    length([
	        1,
	        2,
	        3,
	        4,
	        5,
	        6,
	        7,
	        8,
	        9,
	        10,
	        11,
	        12,
	        13,
	        14,
	        15,
	        16,
	        17,
	        18,
	        19,
	        20,
	        21,
	    ])
	"""
	pass

# --- wide-tabs (stable)
def length_rst():
	"""
	Do cool stuff::

	    length(
	            [
	                    1,
	                    2,
	                    3,
	                    4,
	                    5,
	                    6,
	                    7,
	                    8,
	                    9,
	                    10,
	                    11,
	                    12,
	                    13,
	                    14,
	                    15,
	                    16,
	                    17,
	                    18,
	                    19,
	                    20,
	                    21,
	            ]
	    )
	"""
	pass

# --- wide-tabs (preview)
def length_rst():
	"""
	Do cool stuff::

	    length([
	            1,
	            2,
	            3,
	            4,
	            5,
	            6,
	            7,
	            8,
	            9,
	            10,
	            11,
	            12,
	            13,
	            14,
	            15,
	            16,
	            17,
	            18,
	            19,
	            20,
	            21,
	    ])
	"""
	pass
```

Nesting the literal block costs another four columns. Removing `, 21` saves exactly that much,
so the call still wraps. With four spaces per indent, stable can keep the list itself on one
line.

```py
def length_rst_in_section():
    """
    Examples:
        Do cool stuff::

            length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20])
    """
    pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def length_rst_in_section():
    """
    Examples:
        Do cool stuff::

            length(
                [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
            )
    """
    pass

# --- four-spaces (preview)
def length_rst_in_section():
    """
    Examples:
        Do cool stuff::

            length([
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                13,
                14,
                15,
                16,
                17,
                18,
                19,
                20,
            ])
    """
    pass

# --- two-spaces (stable)
def length_rst_in_section():
  """
  Examples:
      Do cool stuff::

          length(
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
          )
  """
  pass

# --- two-spaces (preview)
def length_rst_in_section():
  """
  Examples:
      Do cool stuff::

          length([
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            19,
            20,
          ])
  """
  pass

# --- tabs (stable)
def length_rst_in_section():
	"""
	Examples:
	    Do cool stuff::

	        length(
	            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
	        )
	"""
	pass

# --- tabs (preview)
def length_rst_in_section():
	"""
	Examples:
	    Do cool stuff::

	        length([
	            1,
	            2,
	            3,
	            4,
	            5,
	            6,
	            7,
	            8,
	            9,
	            10,
	            11,
	            12,
	            13,
	            14,
	            15,
	            16,
	            17,
	            18,
	            19,
	            20,
	        ])
	"""
	pass

# --- wide-tabs (stable)
def length_rst_in_section():
	"""
	Examples:
	    Do cool stuff::

	        length(
	                [
	                        1,
	                        2,
	                        3,
	                        4,
	                        5,
	                        6,
	                        7,
	                        8,
	                        9,
	                        10,
	                        11,
	                        12,
	                        13,
	                        14,
	                        15,
	                        16,
	                        17,
	                        18,
	                        19,
	                        20,
	                ]
	        )
	"""
	pass

# --- wide-tabs (preview)
def length_rst_in_section():
	"""
	Examples:
	    Do cool stuff::

	        length([
	                1,
	                2,
	                3,
	                4,
	                5,
	                6,
	                7,
	                8,
	                9,
	                10,
	                11,
	                12,
	                13,
	                14,
	                15,
	                16,
	                17,
	                18,
	                19,
	                20,
	        ])
	"""
	pass
```
