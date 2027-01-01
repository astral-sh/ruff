"""Conversion functions between RGB and other color systems.

This modules provides two functions for each color system ABC:

  rgb_to_abc(r, g, b) --> a, b, c
  abc_to_rgb(a, b, c) --> r, g, b

All inputs and outputs are triples of floats in the range [0.0...1.0]
(with the exception of I and Q, which covers a slightly larger range).
Inputs outside the valid range may cause exceptions or invalid outputs.

Supported color systems:
RGB: Red, Green, Blue components
YIQ: Luminance, Chrominance (used by composite video signals)
HLS: Hue, Luminance, Saturation
HSV: Hue, Saturation, Value
"""

from _typeshed import FloatInt
from typing import Final

__all__ = ["rgb_to_yiq", "yiq_to_rgb", "rgb_to_hls", "hls_to_rgb", "rgb_to_hsv", "hsv_to_rgb"]

def rgb_to_yiq(r: FloatInt, g: FloatInt, b: FloatInt) -> tuple[float, float, float]: ...
def yiq_to_rgb(y: FloatInt, i: FloatInt, q: FloatInt) -> tuple[float, float, float]: ...
def rgb_to_hls(r: FloatInt, g: FloatInt, b: FloatInt) -> tuple[float, float, float]: ...
def hls_to_rgb(h: FloatInt, l: FloatInt, s: FloatInt) -> tuple[float | int, float | int, float | int]: ...
def rgb_to_hsv(r: FloatInt, g: FloatInt, b: FloatInt) -> tuple[float, float, float | int]: ...
def hsv_to_rgb(h: FloatInt, s: FloatInt, v: FloatInt) -> tuple[float | int, float | int, float | int]: ...

# undocumented
ONE_THIRD: Final[float]
ONE_SIXTH: Final[float]
TWO_THIRD: Final[float]
