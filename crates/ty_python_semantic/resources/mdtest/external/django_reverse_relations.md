# Django reverse relations

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["django-stubs==6.1.3"]
```

## Other model is in the same module

Django adds a `book_set` manager to each `Author` instance for the books that reference it.

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

class Movie(models.Model):
    pass
```

Django does not add a `movie_set` accessor because `Movie` has no relation to `Author`.

`library/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown

def _(author: Author):
    author.movie_set  # error: [missing-attribute]
```

## Other model is in the same app

An app can split its models across modules and re-export them from the `models` package.

`library/__init__.py`:

```py
# empty
```

`library/models/__init__.py`:

```py
from .author import Author as Author
from .book import Book as Book
```

`library/models/author.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/models/book.py`:

```py
from django.db import models

from .author import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`library/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Model not re-exported by the `models` package

At runtime, Django registers `Book` when the `book` module is imported. This makes `author.book_set`
available even though the `models` package does not re-export `Book`.

`library/__init__.py`:

```py
# empty
```

`library/models/__init__.py`:

```py
from . import book
from .author import Author as Author
```

`library/models/author.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/models/book.py`:

```py
from django.db import models

from .author import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`library/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Models defined outside the `models` module

An app's `models.py` can import models defined in sibling modules.

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from .author import Author as Author
from .book import Book as Book
```

`library/author.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/book.py`:

```py
from django.db import models

from .author import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`library/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Other model is in a different app

When both apps are installed, Django adds `book_set` to `Author` even though the `authors` app never
imports `library`.

`authors/__init__.py`:

```py
# empty
```

`authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

from authors.models import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`authors/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Reverse relation on a third-party model

A first-party model can add a reverse accessor to Django's built-in `User` model.

`settings.py`:

```py
INSTALLED_APPS = [
    "django.contrib.contenttypes",
    "django.contrib.auth",
    "library",
]
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.contrib.auth.models import User
from django.db import models

class Book(models.Model):
    author = models.ForeignKey(User, on_delete=models.CASCADE)
```

`library/views.py`:

```py
from django.contrib.auth.models import User

def _(user: User):
    # TODO: Infer `RelatedManager[Book]` for `user.book_set` and `QuerySet[Book]` for `books.all()`.
    books = user.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Both models are in the same third-party module

`settings.py`:

```py
INSTALLED_APPS = [
    "library",
]
```

`/.venv/<path-to-site-packages>/library/__init__.py`:

```py
# empty
```

`/.venv/<path-to-site-packages>/library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`views.py`:

```py
from library.models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Models are in different third-party packages

When both apps are installed, Django adds `book_set` to `Author` even though the `authors` package
never imports `library`.

`settings.py`:

```py
INSTALLED_APPS = [
    "authors",
    "library",
]
```

`/.venv/<path-to-site-packages>/authors/__init__.py`:

```py
# empty
```

`/.venv/<path-to-site-packages>/authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`/.venv/<path-to-site-packages>/library/__init__.py`:

```py
# empty
```

`/.venv/<path-to-site-packages>/library/models.py`:

```py
from django.db import models

from authors.models import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`views.py`:

```py
from authors.models import Author
from library.models import Book

def _(author: Author, book: Book):
    reveal_type(book.author)  # revealed: Author

    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## Reverse relations from multiple apps

When models in different apps refer to `Author`, Django adds a reverse accessor for each relation.

`settings.py`:

```py
INSTALLED_APPS = [
    "authors",
    "library",
    "magazines",
]
```

`authors/__init__.py`:

```py
# empty
```

`authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

from authors.models import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`magazines/__init__.py`:

```py
# empty
```

`magazines/models.py`:

```py
from django.db import models

from authors.models import Author

class Article(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
```

`authors/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set`.
    # error: [missing-attribute]
    reveal_type(author.book_set)  # revealed: Unknown

    # TODO: Infer `RelatedManager[Article]` for `author.article_set`.
    # error: [missing-attribute]
    reveal_type(author.article_set)  # revealed: Unknown
```

## String reference

Django resolves a string of the form `"app_label.ModelName"` without requiring an import of the
referenced model.

`settings.py`:

```py
INSTALLED_APPS = [
    "authors",
    "library",
]
```

`authors/__init__.py`:

```py
# empty
```

`authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

class Book(models.Model):
    author = models.ForeignKey("authors.Author", on_delete=models.CASCADE)
```

`authors/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

## String reference to a model in a nested app

The default app label for `project.authors` is `authors`. Django resolves `"authors.Author"` to
`project.authors.models.Author`, even though `library` also defines a model named `Author`.

`project/__init__.py`:

```py
# empty
```

`project/settings.py`:

```py
INSTALLED_APPS = [
    "project.authors",
    "library",
]
```

`project/authors/__init__.py`:

```py
# empty
```

`project/authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

# This Author should not get `book_set` because Book.author points to the Author in project.authors.
class Author(models.Model):
    pass

class Book(models.Model):
    author = models.ForeignKey("authors.Author", on_delete=models.CASCADE)
```

`project/authors/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```

The `library.Author` model is not affected and does not have a reverse relation to `Book`:

`library/views.py`:

```py
from .models import Author

def _(author: Author):
    author.book_set  # error: [missing-attribute]
```

## Custom reverse accessor with `related_name`

Setting `related_name="books"` changes the reverse accessor from `book_set` to `books`.

`authors/__init__.py`:

```py
# empty
```

`authors/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass
```

`library/__init__.py`:

```py
# empty
```

`library/models.py`:

```py
from django.db import models

from authors.models import Author

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE, related_name="books")
```

`authors/views.py`:

```py
from .models import Author

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.books` and `QuerySet[Book]` for `books.all()`.
    books = author.books  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown

    author.book_set  # error: [missing-attribute]
```

## Disabling the reverse accessor

Setting `related_name="+"` disables the reverse accessor. The forward relation still works.

`library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE, related_name="+")

def _(book: Book, author: Author):
    reveal_type(book.author)  # revealed: Author
    author.book_set  # error: [missing-attribute]
```

## Self-referential foreign key

When a foreign key points to `"self"`, Django adds the reverse accessor to the same model. Here,
`category.category_set` gives access to the category's immediate children.

`library/models.py`:

```py
from django.db import models

class Category(models.Model):
    parent = models.ForeignKey("self", on_delete=models.CASCADE, null=True)

def _(category: Category):
    # TODO: Infer `RelatedManager[Category]` for `children` and `QuerySet[Category]` for `children.all()`.
    children = category.category_set  # error: [missing-attribute]
    reveal_type(children)  # revealed: Unknown
    reveal_type(children.all())  # revealed: Unknown
```

## Foreign key inherited from an abstract model

When a model inherits a foreign key from an abstract base, Django creates the reverse accessor for
the concrete model. Here, `author.book_set` contains instances of `Book`.

`library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Publication(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

    class Meta:
        abstract = True

class Book(Publication):
    pass

def _(author: Author):
    # TODO: Infer `RelatedManager[Book]` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown

    author.publication_set  # error: [missing-attribute]
```

## `OneToOneField`

The reverse accessor returns a single instance. Its default name is the lowercase model name without
the `_set` suffix.

`library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Profile(models.Model):
    author = models.OneToOneField(Author, on_delete=models.CASCADE)

def _(author: Author):
    # TODO: Infer `Profile` for `author.profile`.
    # error: [missing-attribute]
    reveal_type(author.profile)  # revealed: Unknown

    author.profile_set  # error: [missing-attribute]
```

## `ManyToManyField`

The reverse manager `author.book_set` gives access to all books that include the author in
`Book.authors`.

`library/models.py`:

```py
from django.db import models

class Author(models.Model):
    pass

class Book(models.Model):
    authors = models.ManyToManyField(Author)

def _(author: Author):
    # TODO: Infer a `ManyRelatedManager` for `author.book_set` and `QuerySet[Book]` for `books.all()`.
    books = author.book_set  # error: [missing-attribute]
    reveal_type(books)  # revealed: Unknown
    reveal_type(books.all())  # revealed: Unknown
```
