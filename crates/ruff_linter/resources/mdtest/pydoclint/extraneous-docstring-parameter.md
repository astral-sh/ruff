# `extraneous-docstring-parameter` (`DOC102`)

```toml
lint.preview = true
lint.select = ["DOC102"]
lint.pydocstyle.convention = "numpy"
```

## Unknown section headings

An underlined section ends the parameter list even when its name is not a recognized NumPy section.
Neither the heading nor its contents are parameter declarations.

```py
def unknown_section(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    Note
    ----
    explanation
    """
    return value


def multiword_section(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    Custom Details
    --------------
    metadata
    """
    return value


def extra_before_unknown_section(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.
    extra : int
        An extra parameter.

    Note
    ----
    explanation
    """
    return value
```

## Equals underlines

Equals underlines mark section boundaries just like dashed underlines.

```py
def equals_underline(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    metadata
    ========
    explanation
    """
    return value
```

## Untyped parameters

Parameters without type annotations remain part of the parameter list.

```py
def untyped_parameters(value):
    """Describe a value.

    Parameters
    ----------
    value
    """
    return value


def untyped_parameters_with_blank_line(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value

    extra
        An extra parameter.
    """
    return value
```

## Indented headings in descriptions

An underlined heading inside a parameter description does not end the parameter list.

```py
def indented_heading(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        Note
        ----
        More information about the value.
    """
    return value


def extra_after_indented_heading(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value : int
        Note
        ----
        More information about the value.
    extra : int
        An extra parameter.
    """
    return value
```

## Google-style section headings

A heading inside a parameter description keeps the list open. A heading aligned with `Args:` ends it.

```toml
lint.preview = true
lint.select = ["DOC102"]
lint.pydocstyle.convention = "google"
```

```py
def f(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Process a value.

    Args:
        value: The input value.
            Provenance:
                A row from a CSV file.
        extra: An extra parameter.

    Provenance:
        source: A CSV file.
    """
    return value
```

## Google convention

```toml
target-version = "py315"
lint.preview = false
lint.select = ["DOC102"]
lint.pydocstyle.convention = "google"
```

### Documented parameters

Google-style `Args` entries must name parameters in the function signature. An entry for a parameter that is absent from the signature is reported, including when several entries are extraneous.

```py
def add_numbers(b):
    # snapshot: extraneous-docstring-parameter
    """
    Adds two numbers and returns the result.

    Args:
        a (int): The first number to add.
        b (int): The second number to add.

    Returns:
        int: The sum of the two numbers.
    """
    return a + b
```

```snapshot
error[DOC102]: Documented parameter `a` is not in the function's signature
 --> src/mdtest_snippet.py:7:9
  |
7 |         a (int): The first number to add.
  |         ^
help: Remove the extraneous parameter from the docstring
```

```py
def multiply_list_elements(lst):
    # snapshot: extraneous-docstring-parameter
    """
    Multiplies each element in a list by a given multiplier.

    Args:
        lst (list of int): A list of integers.
        multiplier (int): The multiplier for each element in the list.

    Returns:
        list of int: A new list with each element multiplied.
    """
    return [x * multiplier for x in lst]
```

```snapshot
error[DOC102]: Documented parameter `multiplier` is not in the function's signature
  --> src/mdtest_snippet.py:21:9
   |
21 |         multiplier (int): The multiplier for each element in the list.
   |         ^^^^^^^^^^
help: Remove the extraneous parameter from the docstring
```

```py
def find_max_value():
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `numbers` is not in the function's signature"
    """
    Finds the maximum value in a list of numbers.

    Args:
        numbers (list of int): A list of integers to search through.

    Returns:
        int: The maximum value found in the list.
    """
    return max(numbers)
```

```py
def create_user_profile(location="here"):
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `name` is not in the function's signature"
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `age` is not in the function's signature"
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `email` is not in the function's signature"
    """
    Creates a user profile with basic information.

    Args:
        name (str): The name of the user.
        age (int): The age of the user.
        email (str): The user's email address.
        location (str): The location of the user.

    Returns:
        dict: A dictionary containing the user's profile.
    """
    return {"name": name, "age": age, "email": email, "location": location}
```

```py
def calculate_total_price(item_prices, discount):
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `tax_rate` is not in the function's signature"
    """
    Calculates the total price after applying tax and a discount.

    Args:
        item_prices (list of float): A list of prices for each item.
        tax_rate (float): The tax rate to apply.
        discount (float): The discount to subtract from the total.

    Returns:
        float: The final total price after tax and discount.
    """
    total = sum(item_prices)
    total_with_tax = total + (total * tax_rate)
    final_total = total_with_tax - discount
    return final_total
```

```py
def send_email(subject, body, bcc_address=None):
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `to_address` is not in the function's signature"
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `cc_address` is not in the function's signature"
    """
    Sends an email to the specified recipients.

    Args:
        subject (str): The subject of the email.
        body (str): The content of the email.
        to_address (str): The recipient's email address.
        cc_address (str, optional): The email address for CC. Defaults to None.
        bcc_address (str, optional): The email address for BCC. Defaults to None.

    Returns:
        bool: True if the email was sent successfully, False otherwise.
    """
    return True
```

```py
def concatenate_strings(*args):
    """
    Concatenates multiple strings with a specified separator.

    Args:
        separator (str): The separator to use between strings.
        *args (str): Variable length argument list of strings to concatenate.

    Returns:
        str: A single concatenated string.
    """
    return separator.join(args)
```

```py
def process_order(order_id):
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `items` is not in the function's signature"
    # snapshot: extraneous-docstring-parameter
    """
    Processes an order with a list of items and optional order details.

    Args:
        order_id (int): The unique identifier for the order.
        *items (str): Variable length argument list of items in the order.
        **details (dict): Additional details such as shipping method and address.

    Returns:
        dict: A dictionary containing the order summary.
    """
    return {"order_id": order_id, "items": items, "details": details}
```

```snapshot
error[DOC102]: Documented parameter `details` is not in the function's signature
   --> src/mdtest_snippet.py:111:9
    |
111 |         **details (dict): Additional details such as shipping method and address.
    |         ^^^^^^^^^
help: Remove the extraneous parameter from the docstring
```

### Methods

The same check applies to constructors, instance methods, class methods, and static methods.

```py
class Calculator:
    """
    A simple calculator class that can perform basic arithmetic operations.
    """

    # DOC102
    def __init__(self):
        # snapshot: extraneous-docstring-parameter
        """
        Initializes the calculator with an initial value.

        Args:
            value (int, optional): The initial value of the calculator. Defaults to 0.
        """
        self.value = value

    # DOC102
    def add(self, number2):
        # error: 13 [extraneous-docstring-parameter] "Documented parameter `number` is not in the function's signature"
        """
        Adds a number to the current value.

        Args:
            number (int or float): The number to add to the current value.

        Returns:
            int or float: The updated value after addition.
        """
        self.value += number + number2
        return self.value

    # DOC102
    @classmethod
    def from_string(cls):
        # error: 13 [extraneous-docstring-parameter] "Documented parameter `value_str` is not in the function's signature"
        """
        Creates a Calculator instance from a string representation of a number.

        Args:
            value_str (str): The string representing the initial value.

        Returns:
            Calculator: A new instance of Calculator initialized with the value from the string.
        """
        value = float(value_str)
        return cls(value)

    # DOC102
    @staticmethod
    def is_valid_number():
        # error: 13 [extraneous-docstring-parameter] "Documented parameter `number` is not in the function's signature"
        """
        Checks if a given number is valid (int or float).

        Args:
            number (any): The value to check.

        Returns:
            bool: True if the number is valid, False otherwise.
        """
        return isinstance(number, (int, float))
```

```snapshot
error[DOC102]: Documented parameter `value` is not in the function's signature
  --> src/mdtest_snippet.py:13:13
   |
13 |             value (int, optional): The initial value of the calculator. Defaults to 0.
   |             ^^^^^
help: Remove the extraneous parameter from the docstring
```

### Accepted signatures

Variadic parameters, keyword arguments, and documented parameters present in the signature are accepted.

```py
def foo(param1, param2, *args, **kwargs):
    """Foo.

    Args:
        param1 (int): The first parameter.
        param2 (:obj:`str`, optional): The second parameter. Defaults to None.
            Second line of description: should be indented.
        *args: Variable length argument list.
        **kwargs: Arbitrary keyword arguments.
    """
    return
```

<!-- fmt:off -->

```py
def on_server_unloaded(self, server_context: ServerContext) -> None:
    ''' Execute ``on_server_unloaded`` from ``server_lifecycle.py`` (if
    it is defined) when the server cleanly exits. (Before stopping the
    server's ``IOLoop``.)

    Args:
        server_context (ServerContext) :

    .. warning::
        In practice this code may not run, since servers are often killed
        by a signal.


    '''
    return self._lifecycle_handler.on_server_unloaded(server_context)
```

<!-- fmt:on -->

```py
def function_with_kwargs(param1, param2, **kwargs):
    """Function with **kwargs parameter.

    Args:
        param1 (int): The first parameter.
        param2 (str): The second parameter.
        extra_param (str): An extra parameter that may be passed via **kwargs.
        another_extra (int): Another extra parameter.
    """
    return
```

```py
def add_numbers(b):
    """
    Adds two numbers and returns the result.

    Args:
        b: The second number to add.

    Returns:
        int: The sum of the two numbers.
    """
    return
```

### Mismatched names

A similar name still does not match the signature.

```py
def add_numbers(b):
    # error: 9 [extraneous-docstring-parameter] "Documented parameter `a` is not in the function's signature"
    """
    Adds two numbers and returns the result.

    Args:
        a: The first number to add.
        b: The second number to add.

    Returns:
        int: The sum of the two numbers.
    """
    return a + b
```

## NumPy convention

```toml
target-version = "py315"
lint.preview = false
lint.select = ["DOC102"]
lint.pydocstyle.convention = "numpy"
```

### Documented parameters

NumPy-style `Parameters` entries must name parameters in the function signature. Several extraneous entries in the same docstring are reported separately.

```py
def add_numbers(b):
    # snapshot: extraneous-docstring-parameter
    """
    Adds two numbers and returns the result.

    Parameters
    ----------
    a : int
        The first number to add.
    b : int
        The second number to add.

    Returns
    -------
    int
        The sum of the two numbers.
    """
    return a + b
```

```snapshot
error[DOC102]: Documented parameter `a` is not in the function's signature
 --> src/mdtest_snippet.py:8:5
  |
8 |     a : int
  |     ^
help: Remove the extraneous parameter from the docstring
```

```py
def multiply_list_elements(lst):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `multiplier` is not in the function's signature"
    """
    Multiplies each element in a list by a given multiplier.

    Parameters
    ----------
    lst : list of int
        A list of integers.
    multiplier : int
        The multiplier for each element in the list.

    Returns
    -------
    list of int
        A new list with each element multiplied.
    """
    return [x * multiplier for x in lst]
```

```py
def find_max_value():
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `numbers` is not in the function's signature"
    """
    Finds the maximum value in a list of numbers.

    Parameters
    ----------
    numbers : list of int
        A list of integers to search through.

    Returns
    -------
    int
        The maximum value found in the list.
    """
    return max(numbers)
```

```py
def create_user_profile(location="here"):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `name` is not in the function's signature"
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `age` is not in the function's signature"
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `email` is not in the function's signature"
    """
    Creates a user profile with basic information.

    Parameters
    ----------
    name : str
        The name of the user.
    age : int
        The age of the user.
    email : str
        The user's email address.
    location : str, optional
        The location of the user, by default "here".

    Returns
    -------
    dict
        A dictionary containing the user's profile.
    """
    return {"name": name, "age": age, "email": email, "location": location}
```

```py
def calculate_total_price(item_prices, discount):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `tax_rate` is not in the function's signature"
    """
    Calculates the total price after applying tax and a discount.

    Parameters
    ----------
    item_prices : list of float
        A list of prices for each item.
    tax_rate : float
        The tax rate to apply.
    discount : float
        The discount to subtract from the total.

    Returns
    -------
    float
        The final total price after tax and discount.
    """
    total = sum(item_prices)
    total_with_tax = total + (total * tax_rate)
    final_total = total_with_tax - discount
    return final_total
```

```py
def send_email(subject, body, bcc_address=None):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `to_address` is not in the function's signature"
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `cc_address` is not in the function's signature"
    """
    Sends an email to the specified recipients.

    Parameters
    ----------
    subject : str
        The subject of the email.
    body : str
        The content of the email.
    to_address : str
        The recipient's email address.
    cc_address : str, optional
        The email address for CC, by default None.
    bcc_address : str, optional
        The email address for BCC, by default None.

    Returns
    -------
    bool
        True if the email was sent successfully, False otherwise.
    """
    return True
```

```py
def concatenate_strings(*args):
    """
    Concatenates multiple strings with a specified separator.

    Parameters
    ----------
    separator : str
        The separator to use between strings.
    *args : str
        Variable length argument list of strings to concatenate.

    Returns
    -------
    str
        A single concatenated string.
    """
    return True
```

```py
def process_order(order_id):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `items` is not in the function's signature"
    # snapshot: extraneous-docstring-parameter
    """
    Processes an order with a list of items and optional order details.

    Parameters
    ----------
    order_id : int
        The unique identifier for the order.
    *items : str
        Variable length argument list of items in the order.
    **details : dict
        Additional details such as shipping method and address.

    Returns
    -------
    dict
        A dictionary containing the order summary.
    """
    return {"order_id": order_id, "items": items, "details": details}
```

```snapshot
error[DOC102]: Documented parameter `details` is not in the function's signature
   --> src/mdtest_snippet.py:154:5
    |
154 |     **details : dict
    |     ^^^^^^^^^
help: Remove the extraneous parameter from the docstring
```

### Methods

The check also applies to methods, including constructors and methods decorated with `classmethod` or `staticmethod`.

```py
class Calculator:
    """
    A simple calculator class that can perform basic arithmetic operations.
    """

    # DOC102
    def __init__(self):
        # snapshot: extraneous-docstring-parameter
        """
        Initializes the calculator with an initial value.

        Parameters
        ----------
        value : int, optional
            The initial value of the calculator, by default 0.
        """
        self.value = value

    # DOC102
    def add(self, number2):
        # error: 9 [extraneous-docstring-parameter] "Documented parameter `number` is not in the function's signature"
        """
        Adds two numbers to the current value.

        Parameters
        ----------
        number : int or float
            The first number to add.
        number2 : int or float
            The second number to add.

        Returns
        -------
        int or float
            The updated value after addition.
        """
        self.value += number + number2
        return self.value

    # DOC102
    @classmethod
    def from_string(cls):
        # error: 9 [extraneous-docstring-parameter] "Documented parameter `value_str` is not in the function's signature"
        """
        Creates a Calculator instance from a string representation of a number.

        Parameters
        ----------
        value_str : str
            The string representing the initial value.

        Returns
        -------
        Calculator
            A new instance of Calculator initialized with the value from the string.
        """
        value = float(value_str)
        return cls(value)

    # DOC102
    @staticmethod
    def is_valid_number():
        # error: 9 [extraneous-docstring-parameter] "Documented parameter `number` is not in the function's signature"
        """
        Checks if a given number is valid (int or float).

        Parameters
        ----------
        number : any
            The value to check.

        Returns
        -------
        bool
            True if the number is valid, False otherwise.
        """
        return isinstance(number, (int, float))
```

```snapshot
error[DOC102]: Documented parameter `value` is not in the function's signature
  --> src/mdtest_snippet.py:14:9
   |
14 |         value : int, optional
   |         ^^^^^
help: Remove the extraneous parameter from the docstring
```

### Accepted signatures and mismatched names

Keyword arguments and matching names are accepted. A name that is absent from the signature is reported.

```py
def function_with_kwargs(param1, param2, **kwargs):
    """Function with **kwargs parameter.

    Parameters
    ----------
    param1 : int
        The first parameter.
    param2 : str
        The second parameter.
    extra_param : str
        An extra parameter that may be passed via **kwargs.
    another_extra : int
        Another extra parameter.
    """
    return True
```

```py
def add_numbers(b):
    """
    Adds two numbers and returns the result.

    Parameters
    ----------
    b
        The second number to add.

    Returns
    -------
    int
        The sum of the two numbers.
    """
    return a + b
```

```py
def add_numbers(b):
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `a` is not in the function's signature"
    """
    Adds two numbers and returns the result.

    Parameters
    ----------
    a
        The first number to add.
    b
        The second number to add.

    Returns
    -------
    int
        The sum of the two numbers.
    """
    return a + b
```

### Variadic method parameters

Parameters described by a method with variadic arguments can be accepted without reporting spurious names.

```py
class Foo:
    # OK
    def send_help(self, *args: Any) -> Any:
        """|coro|

        Shows the help command for the specified entity if given.
        The entity can be a command or a cog.

        If no entity is given, then it'll show help for the
        entire bot.

        If the entity is a string, then it looks up whether it's a
        :class:`Cog` or a :class:`Command`.

        .. note::

            Due to the way this function works, instead of returning
            something similar to :meth:`~.commands.HelpCommand.command_not_found`
            this returns :class:`None` on bad input or no help command.

        Parameters
        ----------
        entity: Optional[Union[:class:`Command`, :class:`Cog`, :class:`str`]]
            The entity to show help for.

        Returns
        -------
        Any
            The result of the help command, if any.
        """
        return

    # OK
    @classmethod
    async def convert(cls, ctx: Context, argument: str) -> Self:
        """|coro|

        The method that actually converters an argument to the flag mapping.

        Parameters
        ----------
        cls: Type[:class:`FlagConverter`]
            The flag converter class.
        ctx: :class:`Context`
            The invocation context.
        argument: :class:`str`
            The argument to convert from.

        Raises
        ------
        FlagError
            A flag related parsing error.
        CommandError
            A command related error.

        Returns
        -------
        :class:`FlagConverter`
            The flag converter instance with all flags parsed.
        """
        return
```

### Comma-separated declarations

Each name in a comma-separated parameter declaration is checked separately. Matching declarations and declarations without type annotations are accepted.

```py
# DOC102 - Test case from issue #20959: comma-separated parameters
def leq(x: object, y: object) -> bool:
    # snapshot: extraneous-docstring-parameter
    # snapshot: extraneous-docstring-parameter
    """Compare two objects for loose equality.

    Parameters
    ----------
    x1, x2 : object
        Objects.

    Returns
    -------
    bool
        Whether the objects are identical or equal.
    """
    return x is y or x == y
```

```snapshot
error[DOC102]: Documented parameter `x1` is not in the function's signature
 --> src/mdtest_snippet.py:9:5
  |
9 |     x1, x2 : object
  |     ^^
help: Remove the extraneous parameter from the docstring


error[DOC102]: Documented parameter `x2` is not in the function's signature
 --> src/mdtest_snippet.py:9:9
  |
9 |     x1, x2 : object
  |         ^^
help: Remove the extraneous parameter from the docstring
```

```py
# OK - comma-separated parameters that match function signature
def compare_values(x1: int, x2: int) -> bool:
    """Compare two integer values.

    Parameters
    ----------
    x1, x2 : int
        Values to compare.

    Returns
    -------
    bool
        True if values are equal.
    """
    return x1 == x2
```

```py
# DOC102 - mixed comma-separated and regular parameters
def process_data(data, x1: str, x2: str) -> str:
    # error: 5 [extraneous-docstring-parameter] "Documented parameter `extra_param` is not in the function's signature"
    """Process data with multiple string parameters.

    Parameters
    ----------
    data : list
        Input data to process.
    x1, x2 : str
        String parameters for processing.
    extra_param : str
        Extra parameter not in signature.

    Returns
    -------
    str
        Processed result.
    """
    return f"{x1}{x2}{len(data)}"
```

```py
def baz(x: int) -> int:
    """
    Show a `Warnings` DOC102 false positive.

    Parameters
    ----------
    x : int

    Warnings
    --------
    This function demonstrates a DOC102 false positive

    Returns
    -------
    int
    """
    return x
```

```py
# OK - comma-separated parameters without type annotations
def add_numbers(a, b):
    """
    Adds two numbers and returns the result.

    Parameters
    ----------
    a, b
        The numbers to add.

    Returns
    -------
    int
        The sum of the two numbers.
    """
    return a + b
```
