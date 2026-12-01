namespace AdventOfCode.Common;

public static class ProjectionEqualityComparer
{
    public static IEqualityComparer<T> Create<T>(Func<T?, T?, bool> equalityFunction) =>
        new ProjectionEqualityComparerImpl<T>(equalityFunction, EqualityComparer<T>.Default.GetHashCode!);

    public static IEqualityComparer<T> Create<T>(Func<T?, T?, bool> equalityFunction, Func<T, int> hashFunction) =>
        new ProjectionEqualityComparerImpl<T>(equalityFunction, hashFunction);

    private sealed class ProjectionEqualityComparerImpl<T>(
        Func<T?, T?, bool> equalityFunction,
        Func<T, int> hashFunction
    ) : EqualityComparer<T>
    {
        public override bool Equals(T? x, T? y) => equalityFunction(x, y);

        public override int GetHashCode(T obj) => hashFunction(obj);
    }
}
