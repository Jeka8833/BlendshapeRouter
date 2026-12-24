"""Prints everything public of the Python library, one line for each thing. tools/api_check.py compares it with tests/api/python.txt.
Every argument has its own line: a new one at the end with a default value breaks nobody."""
import enum
import inspect

import blendshape_router as library

FROM_THE_LANGUAGE = {*dir(object), *dir(Exception), *dir(enum.IntEnum), "__dataclass_fields__", "__dataclass_params__", "__match_args__",
                     "__replace__", "__annotations__", "__weakref__", "__slots__", "__static_attributes__", "__firstlineno__"}


def function(name, thing):
    signature = inspect.signature(thing)
    kind = "async def" if inspect.iscoroutinefunction(thing) else "def"
    arguments = [p for p in signature.parameters.values() if p.name not in ("self", "cls")]
    returns = "" if signature.return_annotation is inspect.Signature.empty else f" -> {show(signature.return_annotation)}"
    print(f"{kind} {name}{returns}, needs {sum(p.default is p.empty for p in arguments)} arguments")
    for place, p in enumerate(arguments):
        annotation = "" if p.annotation is p.empty else f": {show(p.annotation)}"
        print(f"{name} argument {place + 1}: {p.name}{annotation}{'' if p.default is p.empty else f' = {p.default!r}'}")


def show(annotation):
    return (annotation if isinstance(annotation, str) else inspect.formatannotation(annotation)).replace("blendshape_router.", "")


for name in library.__all__:
    thing = getattr(library, name)
    if isinstance(thing, type) and issubclass(thing, enum.Enum):
        for member in thing:
            print(f"enum {name}.{member.name} = {member.value}")
    elif isinstance(thing, type):
        print(f"class {name}({', '.join(b.__name__ for b in thing.__bases__)})")
        if "__init__" in vars(thing):
            function(f"{name}.__init__", thing.__init__)
        for key, value in vars(thing).items():
            if key.startswith("_") or key in FROM_THE_LANGUAGE:
                continue
            if isinstance(value, (staticmethod, classmethod)):
                function(f"{name}.{key}", value.__func__)
            elif inspect.isfunction(value):
                function(f"{name}.{key}", value)
            else:
                print(f"{name}.{key}: attribute")
    elif callable(thing):
        function(name, thing)
    elif name != "PACKAGE_VERSION":
        print(f"{name} = {thing!r}")
