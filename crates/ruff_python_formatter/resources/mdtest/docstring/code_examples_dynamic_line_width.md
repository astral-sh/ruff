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

````snapshot
--- four-spaces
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

--- two-spaces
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

--- tabs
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

--- wide-tabs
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

````snapshot
--- four-spaces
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

--- two-spaces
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

--- tabs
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

--- wide-tabs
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

````snapshot
--- four-spaces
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

--- two-spaces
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

--- tabs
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

--- wide-tabs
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

````snapshot
--- four-spaces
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

--- two-spaces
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

--- tabs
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

--- wide-tabs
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

````snapshot
--- four-spaces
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

--- two-spaces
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

--- tabs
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

--- wide-tabs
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

```snapshot
--- two-spaces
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

--- tabs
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

--- wide-tabs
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

```snapshot
--- four-spaces (preview)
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

--- two-spaces
class DoctestExtraIndent2:
  def example2():
    """
    Regular docstring of class method.

    Examples
    --------
    >>> df = pl.DataFrame({"foo": [1, 2, 3], "bar": [6, 7, 8], "ham": ["a", "b", "c"]})
    """

--- tabs (stable)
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

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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

```snapshot
--- two-spaces
def doctest_extra_indent3():
  """
  Pragma comment.

  Examples
  --------
  >>> af1, af2, af3 = pl.align_frames(df1, df2, df3, on="dt")  # doctest: +IGNORE_RESULT
  """

--- tabs
def doctest_extra_indent3():
	"""
	Pragma comment.

	Examples
	--------
	>>> af1, af2, af3 = pl.align_frames(
	...     df1, df2, df3, on="dt"
	... )  # doctest: +IGNORE_RESULT
	"""

--- wide-tabs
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

The example can be indented further than the surrounding text
([#13358](https://github.com/astral-sh/ruff/issues/13358)).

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

```snapshot
--- four-spaces (stable)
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

--- four-spaces (preview)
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

--- two-spaces (stable)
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

--- two-spaces (preview)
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

--- tabs (stable)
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

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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

```snapshot
--- four-spaces (stable)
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

--- four-spaces (preview)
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

--- two-spaces (stable)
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

--- two-spaces (preview)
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

--- tabs (stable)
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

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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

```snapshot
--- four-spaces (stable)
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

--- four-spaces (preview)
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

--- two-spaces (stable)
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

--- two-spaces (preview)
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

--- tabs (stable)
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

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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

```py
def length_rst():
    """
    Do cool stuff::

        length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21])
    """
    pass
```

```snapshot
--- four-spaces (stable)
def length_rst():
    """
    Do cool stuff::

        length(
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
        )
    """
    pass

--- four-spaces (preview)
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

--- two-spaces (stable)
def length_rst():
  """
  Do cool stuff::

      length(
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
      )
  """
  pass

--- two-spaces (preview)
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

--- tabs (stable)
def length_rst():
	"""
	Do cool stuff::

	    length(
	        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
	    )
	"""
	pass

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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

```py
def length_rst_in_section():
    """
    Examples:
        Do cool stuff::

            length([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20])
    """
    pass
```

```snapshot
--- four-spaces (stable)
def length_rst_in_section():
    """
    Examples:
        Do cool stuff::

            length(
                [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
            )
    """
    pass

--- four-spaces (preview)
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

--- two-spaces (stable)
def length_rst_in_section():
  """
  Examples:
      Do cool stuff::

          length(
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
          )
  """
  pass

--- two-spaces (preview)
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

--- tabs (stable)
def length_rst_in_section():
	"""
	Examples:
	    Do cool stuff::

	        length(
	            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
	        )
	"""
	pass

--- tabs (preview)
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

--- wide-tabs (stable)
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

--- wide-tabs (preview)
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
