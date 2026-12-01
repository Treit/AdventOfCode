using System.Runtime.InteropServices;

namespace AdventOfCode.Common.Extensions;

public static class SpanExtensions
{
    public static SpanByteLineEnumerator EnumerateLines(this ReadOnlySpan<byte> span) => new(span);
    public static SpanByteLineLengthEnumerator EnumerateLines(this ReadOnlySpan<byte> span, int length) => new(span, length);
}

[StructLayout(LayoutKind.Auto)]
public ref struct SpanByteLineEnumerator
{
    private ReadOnlySpan<byte> _remaining;
    private bool _isEnumeratorActive;

    internal SpanByteLineEnumerator(ReadOnlySpan<byte> buffer)
    {
        _remaining = buffer;
        Current = default;
        _isEnumeratorActive = true;
    }

    public ReadOnlySpan<byte> Current { get; private set; }

    public readonly SpanByteLineEnumerator GetEnumerator() => this;

    public bool MoveNext()
    {
        if (!_isEnumeratorActive)
        {
            return false;
        }

        var remaining = _remaining;
        var idx = remaining.IndexOf("\n"u8);

        if ((uint)idx < (uint)remaining.Length)
        {
            Current = remaining[..idx];
            _remaining = remaining[(idx + 1)..];
        }
        else
        {
            Current = remaining;
            _remaining = default;
            _isEnumeratorActive = false;
        }

        return true;
    }
}

[StructLayout(LayoutKind.Auto)]
public ref struct SpanByteLineLengthEnumerator
{
    private readonly int _length;
    private ReadOnlySpan<byte> _remaining;
    private bool _isEnumeratorActive;

    internal SpanByteLineLengthEnumerator(ReadOnlySpan<byte> buffer, int length)
    {
        _length = length;
        _remaining = buffer;
        Current = default;
        _isEnumeratorActive = true;
    }

    public ReadOnlySpan<byte> Current { get; private set; }

    public readonly SpanByteLineLengthEnumerator GetEnumerator() => this;

    public bool MoveNext()
    {
        if (!_isEnumeratorActive)
        {
            return false;
        }

        var remaining = _remaining;

        if ((uint)_length < (uint)remaining.Length)
        {
            Current = remaining[.._length];
            _remaining = remaining[(_length + 1)..];
        }
        else
        {
            Current = remaining;
            _remaining = default;
            _isEnumeratorActive = false;
        }

        return true;
    }
}
