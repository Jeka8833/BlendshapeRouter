// Prints everything public of the C# library, one line for each thing. tools/api_check.py compares it with tests/api/csharp.txt.
using System.Collections;
using System.Globalization;
using System.Reflection;
using System.Runtime.CompilerServices;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
const BindingFlags Own = BindingFlags.Public | BindingFlags.Instance | BindingFlags.Static | BindingFlags.DeclaredOnly;
var nullable = new NullabilityInfoContext();
string Name(Type t) => t.IsGenericParameter ? t.Name : t.IsArray ? Name(t.GetElementType()!) + "[]"
    : Nullable.GetUnderlyingType(t) is Type value ? Name(value) + "?"
    : t.IsGenericType ? $"{t.Name.Split('`')[0]}<{string.Join(", ", t.GetGenericArguments().Select(Name))}>"
    : t.IsNested ? $"{Name(t.DeclaringType!)}.{t.Name}" : t.Name;
string Null(NullabilityInfo info) => info.ReadState == NullabilityState.Nullable && !info.Type.IsValueType ? "?" : "";
string List(MethodBase m) => string.Join(", ", m.GetParameters().Select(p =>
    $"{Name(p.ParameterType)}{Null(nullable.Create(p))} {p.Name}{(p.HasDefaultValue ? $" = {p.DefaultValue ?? "null"}" : "")}"));
string Show(object? value) => value switch
{
    null => "null",
    string text => $"\"{text}\"",
    IEnumerable list => $"[{string.Join(", ", list.Cast<object?>().Select(Show))}]",
    _ => Convert.ToString(value, CultureInfo.InvariantCulture)!,
};
// Made by the compiler for every record.
string[] record = ["Equals", "GetHashCode", "ToString", "Deconstruct", "<Clone>$", "op_Equality", "op_Inequality"];

foreach (Type t in typeof(BlendshapeRouter.Router).Assembly.GetExportedTypes())
{
    string type = Name(t);
    if (t.IsEnum)
    {
        foreach (object value in Enum.GetValues(t)) Console.WriteLine($"enum {type}.{value} = {Convert.ToInt64(value)}");
        continue;
    }
    string kind = t.IsInterface ? "interface" : t.IsValueType ? "struct" : t.IsAbstract && t.IsSealed ? "static class" : "class";
    string parents = string.Join(", ", new[] { t.BaseType }.Where(b => b is not null && b != typeof(object) && b != typeof(ValueType))
        .Concat(t.GetInterfaces().Where(i => !i.Name.StartsWith("IEquatable"))).Select(b => Name(b!)));
    Console.WriteLine($"{kind} {type}{(parents == "" ? "" : " : " + parents)}");
    foreach (ConstructorInfo c in t.GetConstructors()) Console.WriteLine($"{type}: new({List(c)})");
    foreach (PropertyInfo p in t.GetProperties(Own)) Console.WriteLine($"{type}: {Name(p.PropertyType)}{Null(nullable.Create(p))} {p.Name}");
    foreach (FieldInfo f in t.GetFields(Own)) Console.WriteLine($"{type}: field {Name(f.FieldType)} {f.Name}");
    foreach (MethodInfo m in t.GetMethods(Own).Where(m => !m.IsSpecialName && !record.Contains(m.Name) && !m.IsDefined(typeof(CompilerGeneratedAttribute))))
        Console.WriteLine($"{type}: {(m.IsStatic ? "static " : "")}{Name(m.ReturnType)}{Null(nullable.Create(m.ReturnParameter))} {m.Name}({List(m)})");
    if (t.GetMethod("Defaults", Type.EmptyTypes)?.Invoke(null, null) is object defaults)
        foreach (PropertyInfo p in t.GetProperties(Own)) Console.WriteLine($"default {type}.{p.Name} = {Show(p.GetValue(defaults))}");
}
