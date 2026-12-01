def nested_docstring():
    """Do nothing.

    Document other functions like this:
    ```
    def func(param1) -> str:
        '''Do nothing.

        Args:
            param1 (type): Description of param1.

        Returns:
            str: Description of the return value.
        '''
    ```
    """


def info_string():
    """Do nothing.

    ```python
    def func():
        '''Do nothing.

        returns:
            Nothing.
        '''
    ```
    """


def longer_fence():
    """Do nothing.

    ````markdown
    ```
    still inside the outer fence.

        Returns:
            Nothing.
    ```
    ````
    """


def section_after_fence():
    """Do nothing.

    ```
    not a section.

        Args:
            x: Nothing.
    ```

        Returns:
            Nothing.
    """


def unterminated_fence():
    """Do nothing.

    ```
    the fence is never closed.

        Returns:
            Nothing.
    """


def inline_code():
    """Do nothing.

    ```inline code``` doesn't open a fence.

        Returns:
            Nothing.
    """


def tilde_underlines():
    """Do nothing.

    Details
    ~~~~~~~

    A reStructuredText heading doesn't open a fence.

        Returns:
            Nothing.
    """
