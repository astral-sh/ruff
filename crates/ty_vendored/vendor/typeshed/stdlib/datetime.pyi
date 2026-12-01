"""Specific date/time and related types.

See https://data.iana.org/time-zones/tz-link.html for
time zone and DST data sources.
"""

import sys
from _typeshed import FloatInt
from abc import abstractmethod
from time import struct_time
from typing import Any, ClassVar, Final, Generic, Literal, SupportsIndex, TypeAlias, TypeVar, final, overload, type_check_only
from typing_extensions import CapsuleType, Never, Self, deprecated, disjoint_base

if sys.version_info >= (3, 11):
    __all__ = ("date", "datetime", "time", "timedelta", "timezone", "tzinfo", "MINYEAR", "MAXYEAR", "UTC")
else:
    __all__ = ("date", "datetime", "time", "timedelta", "timezone", "tzinfo", "MINYEAR", "MAXYEAR")

MINYEAR: Final = 1
MAXYEAR: Final = 9999

class tzinfo:
    """Abstract base class for time zone info objects.

    Subclasses must override the tzname(), utcoffset() and dst() methods.
    """

    @abstractmethod
    def tzname(self, dt: datetime | None, /) -> str | None:
        """datetime -> string name of time zone."""

    @abstractmethod
    def utcoffset(self, dt: datetime | None, /) -> timedelta | None:
        """datetime -> timedelta showing offset from UTC, negative values indicating West of UTC"""

    @abstractmethod
    def dst(self, dt: datetime | None, /) -> timedelta | None:
        """datetime -> DST offset as timedelta positive east of UTC."""

    def fromutc(self, dt: datetime, /) -> datetime:
        """datetime in UTC -> datetime in local time."""

# Alias required to avoid name conflicts with date(time).tzinfo.
_TzInfo: TypeAlias = tzinfo

@final
class timezone(tzinfo):
    """Fixed offset from UTC implementation of tzinfo."""

    utc: ClassVar[timezone]
    min: ClassVar[timezone]
    max: ClassVar[timezone]
    def __new__(cls, offset: timedelta, name: str = ...) -> Self: ...
    def tzname(self, dt: datetime | None, /) -> str:
        """If name is specified when timezone is created, returns the name.  Otherwise returns offset as 'UTC(+|-)HH:MM'."""

    def utcoffset(self, dt: datetime | None, /) -> timedelta:
        """Return fixed offset."""

    def dst(self, dt: datetime | None, /) -> None:
        """Return None."""

    def __hash__(self) -> int: ...
    def __eq__(self, value: object, /) -> bool: ...

if sys.version_info >= (3, 11):
    UTC: timezone

# This class calls itself datetime.IsoCalendarDate. It's neither
# NamedTuple nor structseq.
@final
@type_check_only
class _IsoCalendarDate(tuple[int, int, int]):
    @property
    def year(self) -> int: ...
    @property
    def week(self) -> int: ...
    @property
    def weekday(self) -> int: ...

@disjoint_base
class date:
    """Concrete date type."""

    min: ClassVar[date]
    max: ClassVar[date]
    resolution: ClassVar[timedelta]
    def __new__(cls, year: SupportsIndex, month: SupportsIndex, day: SupportsIndex) -> Self: ...
    @classmethod
    def fromtimestamp(cls, timestamp: FloatInt, /) -> Self:
        """Create a date from a POSIX timestamp.

        The timestamp is a number, e.g. created via time.time(), that is
        interpreted as local time.
        """

    @classmethod
    def today(cls) -> Self:
        """Current date or datetime.

        Equivalent to fromtimestamp(time.time()).
        """

    @classmethod
    def fromordinal(cls, n: int, /) -> Self:
        """Construct a date from a proleptic Gregorian ordinal.

        January 1 of year 1 is day 1.  Only the year, month and day are
        non-zero in the result.
        """

    if sys.version_info >= (3, 15):
        @classmethod
        def fromisoformat(cls, string: str, /) -> Self:
            """Construct a date from a string in ISO 8601 format."""
    else:
        @classmethod
        def fromisoformat(cls, date_string: str, /) -> Self:
            """str -> Construct a date from a string in ISO 8601 format."""

    @classmethod
    def fromisocalendar(cls, year: int, week: int, day: int) -> Self:
        """Construct a date from the ISO year, week number and weekday.

        This is the inverse of the date.isocalendar() function.
        """

    @property
    def year(self) -> int: ...
    @property
    def month(self) -> int: ...
    @property
    def day(self) -> int: ...
    def ctime(self) -> str:
        """Return ctime() style string."""

    if sys.version_info >= (3, 14):
        if sys.version_info >= (3, 15):
            @classmethod
            def strptime(cls, string: str, format: str, /) -> Self:
                """Parse string according to the given date format (like time.strptime()).

                For a list of supported format codes, see the documentation:
                    https://docs.python.org/3/library/datetime.html#format-codes
                """
        else:
            @classmethod
            def strptime(cls, date_string: str, format: str, /) -> Self:
                """string, format -> new date parsed from a string (like time.strptime())."""

    # On <3.12, the name of the parameter in the pure-Python implementation
    # didn't match the name in the C implementation,
    # meaning it is only *safe* to pass it as a keyword argument on 3.12+
    if sys.version_info >= (3, 12):
        def strftime(self, format: str) -> str:
            """Format using strftime().

            Example: "%d/%m/%Y, %H:%M:%S".

            For a list of supported format codes, see the documentation:
                https://docs.python.org/3/library/datetime.html#format-codes
            """

    else:
        def strftime(self, format: str, /) -> str:
            """format -> strftime() style string."""

    def __format__(self, fmt: str, /) -> str:
        """Formats self with strftime."""

    def isoformat(self) -> str:
        """Return string in ISO 8601 format, YYYY-MM-DD."""

    def timetuple(self) -> struct_time:
        """Return time tuple, compatible with time.localtime()."""

    def toordinal(self) -> int:
        """Return proleptic Gregorian ordinal.  January 1 of year 1 is day 1."""

    if sys.version_info >= (3, 13):
        def __replace__(self, /, *, year: SupportsIndex = ..., month: SupportsIndex = ..., day: SupportsIndex = ...) -> Self:
            """The same as replace()."""

    def replace(self, year: SupportsIndex = ..., month: SupportsIndex = ..., day: SupportsIndex = ...) -> Self:
        """Return date with new specified fields."""

    def __le__(self, value: date, /) -> bool: ...
    def __lt__(self, value: date, /) -> bool: ...
    def __ge__(self, value: date, /) -> bool: ...
    def __gt__(self, value: date, /) -> bool: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __add__(self, value: timedelta, /) -> Self:
        """Return self+value."""

    def __radd__(self, value: timedelta, /) -> Self:
        """Return value+self."""

    @overload
    def __sub__(self, value: datetime, /) -> Never:
        """Return self-value."""
    @overload
    def __sub__(self, value: Self, /) -> timedelta: ...
    @overload
    def __sub__(self, value: timedelta, /) -> Self: ...

    def __hash__(self) -> int: ...
    def weekday(self) -> int:
        """Return the day of the week represented by the date.
        Monday == 0 ... Sunday == 6
        """

    def isoweekday(self) -> int:
        """Return the day of the week represented by the date.
        Monday == 1 ... Sunday == 7
        """

    def isocalendar(self) -> _IsoCalendarDate:
        """Return a named tuple containing ISO year, week number, and weekday."""

@disjoint_base
class time:
    """Time with time zone.

    All arguments are optional. tzinfo may be None, or an instance of
    a tzinfo subclass. The remaining arguments may be ints.
    """

    min: ClassVar[time]
    max: ClassVar[time]
    resolution: ClassVar[timedelta]
    def __new__(
        cls,
        hour: SupportsIndex = 0,
        minute: SupportsIndex = 0,
        second: SupportsIndex = 0,
        microsecond: SupportsIndex = 0,
        tzinfo: _TzInfo | None = None,
        *,
        fold: int = 0,
    ) -> Self: ...
    @property
    def hour(self) -> int: ...
    @property
    def minute(self) -> int: ...
    @property
    def second(self) -> int: ...
    @property
    def microsecond(self) -> int: ...
    @property
    def tzinfo(self) -> _TzInfo | None: ...
    @property
    def fold(self) -> int: ...
    def __le__(self, value: time, /) -> bool: ...
    def __lt__(self, value: time, /) -> bool: ...
    def __ge__(self, value: time, /) -> bool: ...
    def __gt__(self, value: time, /) -> bool: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...
    def isoformat(self, timespec: Literal["auto", "hours", "minutes", "seconds", "milliseconds", "microseconds"] = "auto") -> str:
        """Return the time formatted according to ISO.

        The full format is 'HH:MM:SS.mmmmmm+zz:zz'. By default, the
        fractional part is omitted if self.microsecond == 0.

        The optional argument timespec specifies the number of additional
        terms of the time to include. Valid options are 'auto', 'hours',
        'minutes', 'seconds', 'milliseconds' and 'microseconds'.
        """

    if sys.version_info >= (3, 15):
        @classmethod
        def fromisoformat(cls, string: str, /) -> Self:
            """Construct a time from a string in ISO 8601 format."""
    else:
        @classmethod
        def fromisoformat(cls, time_string: str, /) -> Self:
            """string -> time from a string in ISO 8601 format"""

    if sys.version_info >= (3, 14):
        if sys.version_info >= (3, 15):
            @classmethod
            def strptime(cls, string: str, format: str, /) -> Self:
                """Parse string according to the given time format (like time.strptime()).

                For a list of supported format codes, see the documentation:
                    https://docs.python.org/3/library/datetime.html#format-codes
                """
        else:
            @classmethod
            def strptime(cls, date_string: str, format: str, /) -> Self:
                """string, format -> new time parsed from a string (like time.strptime())."""

    # On <3.12, the name of the parameter in the pure-Python implementation
    # didn't match the name in the C implementation,
    # meaning it is only *safe* to pass it as a keyword argument on 3.12+
    if sys.version_info >= (3, 12):
        def strftime(self, format: str) -> str:
            """Format using strftime().

            The date part of the timestamp passed to underlying strftime should
            not be used.

            For a list of supported format codes, see the documentation:
                https://docs.python.org/3/library/datetime.html#format-codes
            """

    else:
        def strftime(self, format: str, /) -> str:
            """format -> strftime() style string."""

    def __format__(self, fmt: str, /) -> str:
        """Formats self with strftime."""

    def utcoffset(self) -> timedelta | None:
        """Return self.tzinfo.utcoffset(self)."""

    def tzname(self) -> str | None:
        """Return self.tzinfo.tzname(self)."""

    def dst(self) -> timedelta | None:
        """Return self.tzinfo.dst(self)."""

    if sys.version_info >= (3, 13):
        def __replace__(
            self,
            /,
            *,
            hour: SupportsIndex = ...,
            minute: SupportsIndex = ...,
            second: SupportsIndex = ...,
            microsecond: SupportsIndex = ...,
            tzinfo: _TzInfo | None = ...,
            fold: int = ...,
        ) -> Self:
            """The same as replace()."""

    def replace(
        self,
        hour: SupportsIndex = ...,
        minute: SupportsIndex = ...,
        second: SupportsIndex = ...,
        microsecond: SupportsIndex = ...,
        tzinfo: _TzInfo | None = ...,
        *,
        fold: int = ...,
    ) -> Self:
        """Return time with new specified fields."""

_Date: TypeAlias = date
_Time: TypeAlias = time

@disjoint_base
class timedelta:
    """Difference between two datetime values.

    All arguments are optional and default to 0.
    Arguments may be integers or floats, and may be positive or negative.
    """

    min: ClassVar[timedelta]
    max: ClassVar[timedelta]
    resolution: ClassVar[timedelta]
    def __new__(
        cls,
        days: FloatInt = 0,
        seconds: FloatInt = 0,
        microseconds: FloatInt = 0,
        milliseconds: FloatInt = 0,
        minutes: FloatInt = 0,
        hours: FloatInt = 0,
        weeks: FloatInt = 0,
    ) -> Self: ...
    @property
    def days(self) -> int:
        """Number of days."""

    @property
    def seconds(self) -> int:
        """Number of seconds (>= 0 and less than 1 day)."""

    @property
    def microseconds(self) -> int:
        """Number of microseconds (>= 0 and less than 1 second)."""

    def total_seconds(self) -> float:
        """Total seconds in the duration."""

    def __add__(self, value: timedelta, /) -> timedelta:
        """Return self+value."""

    def __radd__(self, value: timedelta, /) -> timedelta:
        """Return value+self."""

    def __sub__(self, value: timedelta, /) -> timedelta:
        """Return self-value."""

    def __rsub__(self, value: timedelta, /) -> timedelta:
        """Return value-self."""

    def __neg__(self) -> timedelta:
        """-self"""

    def __pos__(self) -> timedelta:
        """+self"""

    def __abs__(self) -> timedelta:
        """abs(self)"""

    def __mul__(self, value: FloatInt, /) -> timedelta:
        """Return self*value."""

    def __rmul__(self, value: FloatInt, /) -> timedelta:
        """Return value*self."""

    @overload
    def __floordiv__(self, value: timedelta, /) -> int:
        """Return self//value."""
    @overload
    def __floordiv__(self, value: int, /) -> timedelta: ...

    @overload
    def __truediv__(self, value: timedelta, /) -> float:
        """Return self/value."""
    @overload
    def __truediv__(self, value: FloatInt, /) -> timedelta: ...

    def __mod__(self, value: timedelta, /) -> timedelta:
        """Return self%value."""

    def __divmod__(self, value: timedelta, /) -> tuple[int, timedelta]:
        """Return divmod(self, value)."""

    def __le__(self, value: timedelta, /) -> bool: ...
    def __lt__(self, value: timedelta, /) -> bool: ...
    def __ge__(self, value: timedelta, /) -> bool: ...
    def __gt__(self, value: timedelta, /) -> bool: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __bool__(self) -> bool:
        """True if self else False"""

    def __hash__(self) -> int: ...

_TzInfoT = TypeVar("_TzInfoT", bound=tzinfo | None, default=Any)

@disjoint_base
class datetime(date, Generic[_TzInfoT]):
    """A combination of a date and a time.

    The year, month and day arguments are required. tzinfo may be None, or
    an instance of a tzinfo subclass. The remaining arguments may be ints.
    """

    min: ClassVar[datetime[None]]
    max: ClassVar[datetime[None]]

    @overload
    def __new__(
        cls,
        year: SupportsIndex,
        month: SupportsIndex,
        day: SupportsIndex,
        hour: SupportsIndex = 0,
        minute: SupportsIndex = 0,
        second: SupportsIndex = 0,
        microsecond: SupportsIndex = 0,
        tzinfo: None = None,
        *,
        fold: int = 0,
    ) -> datetime[None]: ...
    @overload
    def __new__(
        cls,
        year: SupportsIndex,
        month: SupportsIndex,
        day: SupportsIndex,
        hour: SupportsIndex = 0,
        minute: SupportsIndex = 0,
        second: SupportsIndex = 0,
        microsecond: SupportsIndex = 0,
        *,
        tzinfo: _TzInfo,
        fold: int = 0,
    ) -> datetime[_TzInfo]: ...
    @overload
    def __new__(
        cls,
        year: SupportsIndex,
        month: SupportsIndex,
        day: SupportsIndex,
        hour: SupportsIndex,
        minute: SupportsIndex,
        second: SupportsIndex,
        microsecond: SupportsIndex,
        tzinfo: _TzInfo,
        *,
        fold: int = 0,
    ) -> datetime[_TzInfo]: ...

    @property
    def hour(self) -> int: ...
    @property
    def minute(self) -> int: ...
    @property
    def second(self) -> int: ...
    @property
    def microsecond(self) -> int: ...
    @property
    def tzinfo(self) -> _TzInfoT: ...
    @property
    def fold(self) -> int: ...
    # On <3.12, the name of the first parameter in the pure-Python implementation
    # didn't match the name in the C implementation,
    # meaning it is only *safe* to pass it as a keyword argument on 3.12+
    if sys.version_info >= (3, 12):
        @overload  # type: ignore[override]
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, tz: None = None) -> datetime[None]:
            """Create a datetime from a POSIX timestamp.

            The timestamp is a number, e.g. created via time.time(), that is
            interpreted as local time.
            """
        @overload
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, tz: _TzInfo) -> datetime[_TzInfo]: ...
        @overload
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, tz: _TzInfo | None) -> datetime[_TzInfo] | datetime[None]: ...
    else:
        @overload  # type: ignore[override]
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, /, tz: None = None) -> datetime[None]:
            """timestamp[, tz] -> tz's local time from POSIX timestamp."""
        @overload
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, /, tz: _TzInfo) -> datetime[_TzInfo]: ...
        @overload
        @classmethod
        def fromtimestamp(cls, timestamp: FloatInt, /, tz: _TzInfo | None) -> datetime[_TzInfo] | datetime[None]: ...

    # fromisoformat returns Self, but we can't specialize "Self"
    if sys.version_info >= (3, 15):
        @classmethod
        def fromisoformat(cls, string: str, /) -> datetime[_TzInfo] | datetime[None]:  # type: ignore[override]
            """Construct a date from a string in ISO 8601 format."""
    else:
        @classmethod
        def fromisoformat(cls, date_string: str, /) -> datetime[_TzInfo] | datetime[None]:  # type: ignore[override]
            """string -> datetime from a string in most ISO 8601 formats"""

    @classmethod
    @deprecated("Use timezone-aware objects to represent datetimes in UTC; e.g. by calling .fromtimestamp(datetime.UTC)")
    def utcfromtimestamp(cls, t: FloatInt, /) -> datetime[None]:
        """Create a naive UTC datetime from a POSIX timestamp."""

    @overload
    @classmethod
    def now(cls, tz: None = None) -> datetime[None]:
        """Returns new datetime object representing current time local to tz.

          tz
            Timezone object.

        If no tz is specified, uses local timezone.
        """
    @overload
    @classmethod
    def now(cls, tz: _TzInfo) -> datetime[_TzInfo]: ...

    @classmethod
    def today(cls) -> datetime[None]:  # type: ignore[override]
        """Current date or datetime.

        Equivalent to fromtimestamp(time.time()).
        """

    @classmethod
    @deprecated("Use timezone-aware objects to represent datetimes in UTC; e.g. by calling .now(datetime.UTC)")
    def utcnow(cls) -> datetime[None]:
        """Return a new datetime representing UTC day and time."""

    @overload
    @classmethod
    def combine(cls, date: _Date, time: _Time) -> datetime[_TzInfo] | datetime[None]:
        """Construct a datetime from a given date and a given time."""
    @overload
    @classmethod
    def combine(cls, date: _Date, time: _Time, tzinfo: None) -> datetime[None]: ...
    @overload
    @classmethod
    def combine(cls, date: _Date, time: _Time, tzinfo: _TzInfo) -> datetime[_TzInfo]: ...

    def timestamp(self) -> float:
        """Return POSIX timestamp as float."""

    def utctimetuple(self) -> struct_time:
        """Return UTC time tuple, compatible with time.localtime()."""

    def date(self) -> _Date:
        """Return date object with same year, month and day."""

    def time(self) -> _Time:
        """Return time object with same time but with tzinfo=None."""

    def timetz(self) -> _Time:
        """Return time object with same time and tzinfo."""

    if sys.version_info >= (3, 13):
        def __replace__(
            self,
            /,
            *,
            year: SupportsIndex = ...,
            month: SupportsIndex = ...,
            day: SupportsIndex = ...,
            hour: SupportsIndex = ...,
            minute: SupportsIndex = ...,
            second: SupportsIndex = ...,
            microsecond: SupportsIndex = ...,
            tzinfo: _TzInfo | None = ...,
            fold: int = ...,
        ) -> Self:
            """The same as replace()."""

    @overload
    def replace(
        self,
        year: SupportsIndex = ...,
        month: SupportsIndex = ...,
        day: SupportsIndex = ...,
        hour: SupportsIndex = ...,
        minute: SupportsIndex = ...,
        second: SupportsIndex = ...,
        microsecond: SupportsIndex = ...,
        *,
        fold: int = ...,
    ) -> Self:
        """Return datetime with new specified fields."""
    @overload
    def replace(
        self,
        year: SupportsIndex,
        month: SupportsIndex,
        day: SupportsIndex,
        hour: SupportsIndex,
        minute: SupportsIndex,
        second: SupportsIndex,
        microsecond: SupportsIndex,
        tzinfo: _TzInfo,
        *,
        fold: int = ...,
    ) -> datetime[_TzInfo]: ...
    @overload
    def replace(
        self,
        year: SupportsIndex = ...,
        month: SupportsIndex = ...,
        day: SupportsIndex = ...,
        hour: SupportsIndex = ...,
        minute: SupportsIndex = ...,
        second: SupportsIndex = ...,
        microsecond: SupportsIndex = ...,
        *,
        tzinfo: _TzInfo,
        fold: int = ...,
    ) -> datetime[_TzInfo]: ...
    @overload
    def replace(
        self,
        year: SupportsIndex,
        month: SupportsIndex,
        day: SupportsIndex,
        hour: SupportsIndex,
        minute: SupportsIndex,
        second: SupportsIndex,
        microsecond: SupportsIndex,
        tzinfo: None,
        *,
        fold: int = ...,
    ) -> datetime[None]: ...
    @overload
    def replace(
        self,
        year: SupportsIndex = ...,
        month: SupportsIndex = ...,
        day: SupportsIndex = ...,
        hour: SupportsIndex = ...,
        minute: SupportsIndex = ...,
        second: SupportsIndex = ...,
        microsecond: SupportsIndex = ...,
        *,
        tzinfo: None,
        fold: int = ...,
    ) -> datetime[None]: ...

    def astimezone(self, tz: _TzInfo | None = None) -> datetime[_TzInfo]:
        """Convert to local time in new timezone tz."""

    def isoformat(
        self, sep: str = "T", timespec: Literal["auto", "hours", "minutes", "seconds", "milliseconds", "microseconds"] = "auto"
    ) -> str:
        """Return the time formatted according to ISO.

        The full format looks like 'YYYY-MM-DD HH:MM:SS.mmmmmm'.
        By default, the fractional part is omitted if self.microsecond == 0.

        If self.tzinfo is not None, the UTC offset is also attached, giving
        a full format of 'YYYY-MM-DD HH:MM:SS.mmmmmm+HH:MM'.

        Optional argument sep specifies the separator between date and
        time, default 'T'.

        The optional argument timespec specifies the number of additional
        terms of the time to include. Valid options are 'auto', 'hours',
        'minutes', 'seconds', 'milliseconds' and 'microseconds'.
        """

    if sys.version_info >= (3, 15):
        @classmethod
        def strptime(cls, string: str, format: str, /) -> Self:
            """Parse string according to the given date and time format (like time.strptime()).

            For a list of supported format codes, see the documentation:
                https://docs.python.org/3/library/datetime.html#format-codes
            """
    else:
        @classmethod
        def strptime(cls, date_string: str, format: str, /) -> Self:
            """string, format -> new datetime parsed from a string (like time.strptime())."""

    def utcoffset(self) -> timedelta | None:
        """Return self.tzinfo.utcoffset(self)."""

    def tzname(self) -> str | None:
        """Return self.tzinfo.tzname(self)."""

    def dst(self) -> timedelta | None:
        """Return self.tzinfo.dst(self)."""

    @overload  # type: ignore[override]
    def __le__(  # type: ignore[overload-overlap]
        self: datetime[_TzInfo] | datetime[_TzInfo | None], value: datetime[_TzInfo] | datetime[_TzInfo | None], /
    ) -> bool: ...  # type: ignore[misc]
    @overload
    def __le__(self: datetime[None] | datetime[_TzInfo | None], value: datetime[None] | datetime[_TzInfo | None], /) -> bool: ...  # type: ignore[misc]
    @overload
    def __le__(self: datetime[Any], value: datetime[Any], /) -> Never: ...

    @overload  # type: ignore[override]
    def __lt__(  # type: ignore[overload-overlap]
        self: datetime[_TzInfo] | datetime[_TzInfo | None], value: datetime[_TzInfo] | datetime[_TzInfo | None], /
    ) -> bool: ...  # type: ignore[misc]
    @overload
    def __lt__(self: datetime[None] | datetime[_TzInfo | None], value: datetime[None] | datetime[_TzInfo | None], /) -> bool: ...  # type: ignore[misc]
    @overload
    def __lt__(self: datetime[Any], value: datetime[Any], /) -> Never: ...

    @overload  # type: ignore[override]
    def __ge__(  # type: ignore[overload-overlap]
        self: datetime[_TzInfo] | datetime[_TzInfo | None], value: datetime[_TzInfo] | datetime[_TzInfo | None], /
    ) -> bool: ...  # type: ignore[misc]
    @overload
    def __ge__(self: datetime[None] | datetime[_TzInfo | None], value: datetime[None] | datetime[_TzInfo | None], /) -> bool: ...  # type: ignore[misc]
    @overload
    def __ge__(self: datetime[Any], value: datetime[Any], /) -> Never: ...

    @overload  # type: ignore[override]
    def __gt__(  # type: ignore[overload-overlap]
        self: datetime[_TzInfo] | datetime[_TzInfo | None], value: datetime[_TzInfo] | datetime[_TzInfo | None], /
    ) -> bool: ...  # type: ignore[misc]
    @overload
    def __gt__(self: datetime[None] | datetime[_TzInfo | None], value: datetime[None] | datetime[_TzInfo | None], /) -> bool: ...  # type: ignore[misc]
    @overload
    def __gt__(self: datetime[Any], value: datetime[Any], /) -> Never: ...

    def __eq__(self, value: object, /) -> bool: ...
    def __hash__(self) -> int: ...

    @overload  # type: ignore[override]
    def __sub__(  # type: ignore[overload-overlap]
        self: datetime[_TzInfo] | datetime[_TzInfo | None], value: datetime[_TzInfo] | datetime[_TzInfo | None], /
    ) -> timedelta:
        """Return self-value."""
    @overload
    def __sub__(  # type: ignore[overload-overlap]
        self: datetime[None] | datetime[_TzInfo | None], value: datetime[None] | datetime[_TzInfo | None], /
    ) -> timedelta: ...
    @overload
    def __sub__(self: datetime[Any], value: datetime[Any], /) -> Never: ...
    @overload
    def __sub__(self, value: timedelta, /) -> Self: ...

datetime_CAPI: CapsuleType
