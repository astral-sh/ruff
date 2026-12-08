# Django

Django support in ty currently relies on the stubs from [django-stubs]:

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["django-stubs==6.1.3"]
```

## Basic model

Define a basic model by subclassing Django's `Model`:

```py
from datetime import date
from django.db import models

class Book(models.Model):
    title = models.CharField(max_length=200)
    published = models.DateField()
    pages = models.IntegerField()
```

Create an instance of this model:

```py
book = Book(
    title="The Hitchhiker's Guide to the Galaxy",
    published=date(1979, 10, 12),
    pages=180,
)

book.save()
```

Attribute access yields types based on the field definitions:

```py
reveal_type(book.title)  # revealed: str
reveal_type(book.published)  # revealed: date
reveal_type(book.pages)  # revealed: int
```

Attribute assignments are checked against the field's *input* type:

```py
book.title = "The Restaurant at the End of the Universe"
book.pages = 208

book.published = "1980-10-12"

book.pages = models.F("pages") + 1

book.published = 123  # error: [invalid-assignment]
book.pages = None  # error: [invalid-assignment]
```

Fields can be omitted during construction (and assigned before saving), so this is also fine:

```py
Book(
    title="The Hitchhiker's Guide to the Galaxy",
    pages=180,
)
```

Invalid field types lead to a type error:

```py
# TODO: Reject the invalid type for `published`.
Book(
    title="The Hitchhiker's Guide to the Galaxy",
    published=123,
    pages=180,
)
```

Unrecognized keyword arguments also lead to an error:

```py
# TODO: Reject the unknown keyword `publised`.
Book(
    title="The Hitchhiker's Guide to the Galaxy",
    publised=date(1979, 10, 12),
    pages=180,
)
```

## Nullable fields

`null=True` adds `None` to the field's value type.

```py
from django.db import models

class Book(models.Model):
    title = models.CharField(max_length=200, null=True)
    pages = models.IntegerField(null=True)

def _(book: Book):
    reveal_type(book.title)  # revealed: str | None
    reveal_type(book.pages)  # revealed: int | None
```

## Field names

The `name` parameter overrides the name of the attribute:

```py
from django.db import models

class Article(models.Model):
    views = models.IntegerField(name="view_count")

article = Article(view_count=1)

# TODO: Should not be an error, and the type should be `int`.
# error: [missing-attribute]
reveal_type(article.view_count)  # revealed: Unknown

# The original field name is not available as an attribute.
# TODO: Should be an missing-attribute error.
article.views

# This is correct:
Article(view_count=1)

# Using the original attribute name is incorrect.
# TODO: Reject the unknown keyword `views`.
Article(views=1)
```

## Primary keys

### Automatic primary key

Django adds an integer `id` field when no primary key is declared. The `pk` attribute is an alias
for the primary key.

```py
from django.db import models

class Book(models.Model):
    title = models.CharField()

reveal_type(Book.pk)  # revealed: property

def _(book: Book):
    reveal_type(book.id)  # revealed: int
    reveal_type(book.pk)  # revealed: int

    book.pk = models.F("id")
    book.pk = "42"
    book.pk = b"invalid"  # error: [invalid-assignment]
    book.id = object()  # error: [invalid-assignment]
```

To save a copy of a model instance, Django lets you clear its automatic primary key.

```py
def copy_book(book: Book):
    book.pk = None
    book._state.adding = True
    book.save()

    reveal_type(book.pk)  # revealed: int
    reveal_type(book.id)  # revealed: int

def _(book: Book, key: int | None):
    book.id = None
    book.pk = key
```

A subclass inherits the primary key behavior of its parent.

```py
class Ebook(Book):
    pass

def _(ebook: Ebook):
    reveal_type(ebook.id)  # revealed: int
```

### Custom primary key

An explicit primary key determines the type of `pk` and prevents Django from adding `id`.

```py
from django.db import models

class Book(models.Model):
    isbn = models.CharField(max_length=13, primary_key=True)

def _(book: Book):
    reveal_type(book.isbn)  # revealed: str
    reveal_type(book.pk)  # revealed: str
    book.pk = None  # error: [invalid-assignment]

    # This is an error now, `id` is not created when a custom primary key is defined.
    book.id  # error: [missing-attribute]
```

Subclassing a model with a custom primary key inherits the primary key behavior and does not
introduce an automatic `id` field.

```py
class Ebook(Book):
    pass

def _(ebook: Ebook):
    reveal_type(ebook.isbn)  # revealed: str
    ebook.id  # error: [missing-attribute]
```

### Explicit `id` field

An explicitly declared `id` keeps its field type:

```py
from django.db import models

class Book(models.Model):
    id = models.CharField(max_length=13, primary_key=True)

class Ebook(Book):
    pass

def _(book: Book, ebook: Ebook):
    reveal_type(book.id)  # revealed: str
    reveal_type(ebook.id)  # revealed: str
```

### ForeignKey and OneToOneField as primary keys

When a `OneToOneField` or `ForeignKey` is the primary key, `pk` has the value type of the related
model's primary key. In the following example, `Book.id` is a UUID field, so `ebook.pk` and
`review.pk` have type `UUID`, while their `book` attributes have type `Book`.

```py
from django.db import models

class Book(models.Model):
    id = models.UUIDField(primary_key=True)
    isbn = models.CharField(max_length=13, unique=True)

class Ebook(models.Model):
    book = models.OneToOneField(Book, on_delete=models.CASCADE, primary_key=True)

class Review(models.Model):
    book = models.ForeignKey(Book, on_delete=models.CASCADE, primary_key=True)

def _(ebook: Ebook, review: Review):
    reveal_type(ebook.book)  # revealed: Book
    reveal_type(ebook.book_id)  # revealed: UUID
    reveal_type(ebook.pk)  # revealed: UUID
    ebook.pk = ebook.book_id
    ebook.pk = models.F("book_id")
    ebook.book_id = 42  # error: [invalid-assignment]
    ebook.pk = ebook.book  # error: [invalid-assignment]
    ebook.id  # error: [missing-attribute]

    reveal_type(review.book)  # revealed: Book
    reveal_type(review.book_id)  # revealed: UUID
    reveal_type(review.pk)  # revealed: UUID
    review.id  # error: [missing-attribute]
```

On the model class, `pk` is a property.

```py
reveal_type(Ebook.pk)  # revealed: property
Ebook.pk.hex  # error: [missing-attribute]
```

With `to_field`, both `pk` and `<field>_id` have the referenced field's value type, even when it
differs from the related model's primary key. Here, `to_field="isbn"` makes `pk` and `book_id` have
type `str`, while `book.pk` still has type `UUID`.

```py
class EbookByIsbn(models.Model):
    book = models.OneToOneField(Book, to_field="isbn", on_delete=models.CASCADE, primary_key=True)

class ReviewByIsbn(models.Model):
    book = models.ForeignKey(Book, to_field="isbn", on_delete=models.CASCADE, primary_key=True)

def _(book: Book, ebook: EbookByIsbn, review: ReviewByIsbn):
    reveal_type(book.pk)  # revealed: UUID

    reveal_type(ebook.book)  # revealed: Book
    reveal_type(ebook.book_id)  # revealed: str
    reveal_type(ebook.pk)  # revealed: str

    reveal_type(review.book)  # revealed: Book
    reveal_type(review.book_id)  # revealed: str
    reveal_type(review.pk)  # revealed: str
```

Here, `to_field="book"` names a relation that is itself the primary key of `Ebook`. Django stores
the UUID from `ebook.book_id`, just as it would if we omitted `to_field`.

```py
class EbookReview(models.Model):
    ebook = models.ForeignKey(Ebook, to_field="book", on_delete=models.CASCADE, primary_key=True)

def _(review: EbookReview):
    reveal_type(review.ebook)  # revealed: Ebook
    reveal_type(review.ebook_id)  # revealed: UUID
    reveal_type(review.pk)  # revealed: UUID
    review.ebook_id = str(review.ebook_id)
```

## Foreign key IDs

### Automatic primary key

A `ForeignKey` field `author` can be used to access the referenced `Author` instance via `.author`.
It also creates an `.author_id` attribute which contains that instance's primary-key value:

```py
from django.db import models

class Author(models.Model):
    pass

class Book(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
    editor = models.ForeignKey(to=Author, on_delete=models.SET_NULL, null=True, related_name="edited_books")

def _(book: Book):
    reveal_type(book.author)  # revealed: Author
    reveal_type(book.author_id)  # revealed: int

    reveal_type(book.editor)  # revealed: Author | None
    reveal_type(book.editor_id)  # revealed: int | None

    book.editor = None
    book.author = None  # error: [invalid-assignment]
```

The ID accepts the target field's input types. Only a nullable relation accepts `None`, even though
Django lets us reset an author's automatic primary key to `None`.

```py
def _(book: Book):
    book.author_id = "1"
    book.author_id = models.F("author_id")
    book.author_id = book.author  # error: [invalid-assignment]
    book.author_id = None  # error: [invalid-assignment]

    book.editor_id = None
    book.editor_id = object()  # error: [invalid-assignment]
```

A `ForeignKey` adds a reverse accessor to the related model. By default, its name is the lowercase
source model name followed by `_set`. The `related_name` parameter overrides this name:

```py
def _(author: Author):
    # TODO: Should not be an error, and the type should be `QuerySet[Book]`.
    # error: [missing-attribute]
    reveal_type(author.book_set.all())  # revealed: Unknown

    # TODO: Should not be an error, and the type should be `QuerySet[Book]`.
    # error: [missing-attribute]
    reveal_type(author.edited_books.all())  # revealed: Unknown
```

Setting `related_name="+"` disables the reverse accessor:

```py
class Review(models.Model):
    reviewer = models.ForeignKey(Author, on_delete=models.CASCADE, related_name="+")

def _(author: Author):
    author.review_set  # error: [missing-attribute]
```

### Custom primary key

The type of `<field>_id` follows the related model's primary key, which need not be an integer:

```py
from django.db import models

class Book(models.Model):
    isbn = models.CharField(max_length=13, primary_key=True)

class Review(models.Model):
    book = models.ForeignKey(Book, on_delete=models.SET_NULL, null=True)

def _(review: Review):
    reveal_type(review.book)  # revealed: Book | None

    reveal_type(review.book_id)  # revealed: str | None
    review.book_id = 123
    review.book_id = None
```

### Explicit target field

With `to_field`, `<field>_id` contains the value of that field instead of the primary key. In the
following example, the foreign key refers to the nullable `isbn` field. Every review must reference
a book, so `review.book_id` cannot be `None`.

```py
from django.db import models

class Book(models.Model):
    id = models.UUIDField(primary_key=True)
    isbn = models.CharField(max_length=13, unique=True, null=True)

class Review(models.Model):
    book = models.ForeignKey(Book, to_field="isbn", on_delete=models.CASCADE)

def _(review: Review):
    reveal_type(review.book)  # revealed: Book

    reveal_type(review.book_id)  # revealed: str
    review.book_id = 123
    review.book_id = None  # error: [invalid-assignment]
```

## Reverse relations

### Other model is in the same module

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

### Other model is in the same app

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

### Model not re-exported by the `models` package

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

### Models defined outside the `models` module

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

### Other model is in a different app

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

### Reverse relation on a third-party model

A first-party model can add a reverse accessor to Django's built-in `User` model.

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

### Both models are in the same third-party module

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

### Models are in different third-party packages

When both apps are installed, Django adds `book_set` to `Author` even though the `authors` package
never imports `library`.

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

### Reverse relations from multiple apps

When models in different apps refer to `Author`, Django adds a reverse accessor for each relation.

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

### String reference

Django resolves a string of the form `"app_label.ModelName"` without requiring an import of the
referenced model.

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

### Custom reverse accessor with `related_name`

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

### Disabling the reverse accessor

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

### Self-referential foreign key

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

### Foreign key inherited from an abstract model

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

### `OneToOneField`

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

### `ManyToManyField`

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

## Choices

The `choices` parameter can be used to map the actual stored values for a field to human-readable
labels. Django adds `get_<field>_display()` methods for fields that have `choices` defined:

```py
from django.db import models

class Article(models.Model):
    status = models.CharField(
        max_length=1,
        choices=[("D", "Draft"), ("P", "Published")],
    )
    visibility = models.CharField(
        name="access",
        max_length=1,
        choices=[("P", "Public"), ("R", "Private")],
    )

article = Article(status="P")

reveal_type(article.status)  # revealed: str
reveal_type(article.get_status_display())  # revealed: str
```

An explicit `name` determines the names of generated methods, overriding the assignment name:

```py
reveal_type(article.get_access_display())  # revealed: str

# A `get_<field>_display()` method for the original field name is not available.
article.get_visibility_display()  # error: [missing-attribute]
```

## Date navigation

Django adds `get_next_by_<field>()` and `get_previous_by_<field>()` methods for date fields that do
not have `null=True`. These methods return the next/previous instance of the corresponding model
when ordered by that specific date field:

```py
from django.db import models

class Article(models.Model):
    published = models.DateField()
    updated = models.DateTimeField()
    reviewed = models.DateField(null=True)

def _(article: Article):
    reveal_type(article.get_next_by_published())  # revealed: Article
    reveal_type(article.get_previous_by_published())  # revealed: Article

    # Date fields with `null=True` do not generate these methods.
    article.get_next_by_reviewed()  # error: [missing-attribute]
    article.get_previous_by_reviewed()  # error: [missing-attribute]
```

`DateTimeField` also generates these methods:

```py
def _(article: Article):
    reveal_type(article.get_next_by_updated())  # revealed: Article
    reveal_type(article.get_previous_by_updated())  # revealed: Article
```

Keyword arguments filter the candidate instances:

```py
def _(article: Article):
    reveal_type(article.get_next_by_published(published__year=2026))  # revealed: Article
    reveal_type(article.get_previous_by_published(published__year=2026))  # revealed: Article
```

These methods return `Self`, so when invoked on subclasses, we get back instances of the subclass:

```py
class NewsArticle(Article):
    pass

def _(article: NewsArticle):
    reveal_type(article.get_next_by_published())  # revealed: NewsArticle
    reveal_type(article.get_previous_by_published())  # revealed: NewsArticle
    reveal_type(Article.get_next_by_published(article))  # revealed: NewsArticle
    reveal_type(Article.get_previous_by_published(article))  # revealed: NewsArticle
```

## Abstract models

### Basic

An abstract model provides reusable fields without creating its own database table. Its concrete
subclasses receive an integer primary key unless they declare or inherit an explicit primary key.

```py
from django.db import models

class AbstractBook(models.Model):
    title = models.CharField(max_length=200)

    class Meta:
        abstract = True

class Ebook(AbstractBook):
    file_size = models.IntegerField()

class Book(AbstractBook):
    isbn = models.CharField(max_length=13, primary_key=True)

def _(abstract: AbstractBook, ebook: Ebook, book: Book):
    # Abstract models do not have an automatic primary key.
    abstract.id  # error: [missing-attribute]

    # Concrete models without an explicit primary key have an automatic integer key.
    reveal_type(ebook.id)  # revealed: int
    reveal_type(ebook.pk)  # revealed: int
    reveal_type(ebook.title)  # revealed: str
    reveal_type(ebook.file_size)  # revealed: int

    # The explicit ISBN primary key prevents an automatic `id`.
    book.id  # error: [missing-attribute]
    reveal_type(book.pk)  # revealed: str
    reveal_type(book.title)  # revealed: str
    reveal_type(book.isbn)  # revealed: str
```

### Annotated abstract setting

A bare annotation for `Meta.abstract` does not make a model abstract.

```py
from django.db import models

class Book(models.Model):
    class Meta:
        abstract: bool

def _(book: Book):
    reveal_type(book.id)  # revealed: int
    reveal_type(book.pk)  # revealed: int
```

When an assignment follows the annotation, its value determines whether the model is abstract.

```py
class AbstractBook(models.Model):
    class Meta:
        abstract: bool
        abstract = True

def _(abstract: AbstractBook):
    abstract.id  # error: [missing-attribute]
```

### Inherited Meta configuration

Django resets an abstract model's `Meta.abstract` to `False`. A child that subclasses this `Meta` is
concrete unless it explicitly sets `abstract = True` again.

```py
from django.db import models

class AbstractBook(models.Model):
    class Meta:
        abstract = True

class NotAbstract(AbstractBook):
    class Meta(AbstractBook.Meta):
        ordering = ["id"]

class Abstract(AbstractBook):
    class Meta(AbstractBook.Meta):
        abstract = True

def _(not_abstract: NotAbstract, abstract: Abstract):
    # concrete models have an automatic primary key
    not_abstract.id

    # abstract models do not:
    abstract.id  # error: [missing-attribute]
```

A model can replace the inherited `Meta` with a new nested class, but an incompatible attribute
still triggers an override error.

```py
class Book(AbstractBook):
    class Meta:  # ok
        ordering = ["id"]

class InvalidBook(AbstractBook):
    Meta: int = 0  # error: [incompatible-attribute-override]
```

Configuration inherited from an ordinary class retains its `abstract` setting.

```py
class Options:
    abstract = True

class InheritedAbstract(models.Model):
    class Meta(Options):
        pass

def _(abstract: InheritedAbstract):
    abstract.id  # error: [missing-attribute]
```

### Multiple inheritance

An abstract base without a primary key does not shadow an inherited `id`, regardless of the base
class order. Regression test for <https://github.com/astral-sh/ty/issues/4822>.

```py
from uuid import uuid4
from django.db import models

class AbstractHasTitle(models.Model):
    title = models.CharField(max_length=200)

    class Meta:
        abstract = True

class AbstractHasId(models.Model):
    id = models.UUIDField(primary_key=True, default=uuid4)

    class Meta:
        abstract = True

class Book1(AbstractHasTitle, AbstractHasId):
    pass

class Book2(AbstractHasId, AbstractHasTitle):
    pass

def _(book1: Book1, book2: Book2):
    reveal_type(book1.id)  # revealed: UUID
    reveal_type(book1.pk)  # revealed: UUID
    reveal_type(book1.title)  # revealed: str

    reveal_type(book2.id)  # revealed: UUID
    reveal_type(book2.pk)  # revealed: UUID
    reveal_type(book2.title)  # revealed: str
```

## Model forms

A model form is configured through a nested `Meta` class. Like a model's `Meta`, it does not have to
inherit from the `Meta` of a base form.

```py
from django import forms
from django.contrib.auth.forms import UserCreationForm
from django.contrib.auth.models import User
from django.db import models

class Book(models.Model):
    title = models.CharField(max_length=200)

class BookForm(forms.ModelForm[Book]):
    class Meta:
        model = Book
        fields = ["title"]

class ChildForm(BookForm):
    class Meta:  # ok
        model = Book
        fields = ["title"]

class SignUpForm(UserCreationForm[User]):
    class Meta:  # ok
        model = User
        fields = ["username"]
```

The `Meta` class of other forms has no special meaning.

```py
class PlainForm(forms.Form):
    class Meta: ...

class ChildPlainForm(PlainForm):
    class Meta: ...  # error: [incompatible-attribute-override]
```

## Completions for generated members

Completions on a model and its instances include the attributes and methods Django generates,
including those inherited from a base model.

```py
from django.db import models
from ty_extensions import static_assert
from ty_extensions._internal import has_member

class Author(models.Model):
    name = models.CharField(primary_key=True)

class Article(models.Model):
    author = models.ForeignKey(Author, on_delete=models.CASCADE)
    status = models.CharField(name="state", choices=[("D", "Draft")])
    published = models.DateField()
    reviewed = models.DateField(null=True)

class NewsArticle(Article):
    pass

def _(article: NewsArticle):
    static_assert(has_member(article, "id"))
    static_assert(has_member(article, "pk"))
    static_assert(has_member(article, "author_id"))
    static_assert(has_member(article, "get_state_display"))
    static_assert(has_member(article, "get_next_by_published"))
    static_assert(has_member(article, "get_previous_by_published"))

    static_assert(has_member(Article, "get_state_display"))
    static_assert(has_member(NewsArticle, "author_id"))

    # The display method uses the explicit field name `state`.
    static_assert(not has_member(article, "get_status_display"))

    # Nullable date fields have no navigation methods.
    static_assert(not has_member(article, "get_next_by_reviewed"))

    # `published` is a date field, so it has no foreign key ID.
    static_assert(not has_member(article, "published_id"))

    # `Author` declares its own primary key, so Django doesn't add an automatic `id`.
    static_assert(not has_member(Author, "id"))
```

[django-stubs]: https://github.com/typeddjango/django-stubs
