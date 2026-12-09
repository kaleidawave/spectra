---
format:
    transform: falsy
---

### Skip

Tests that end in `(skip)` in their own header or a parent header are marked as skip

````markdown
## A

### A1

```
a1?
```

```
a1!
```

### A2 (skip)

```
a2?
```

```
a2!
```

### A3

```
a3?
```

```
a3!
```

## B (skip)

### B1

```
b1?
```

```
b1!
```

### B2

```
b2?
```

```
b2!
```

### B3

```
b3?
```

```
b3!
```

## C

### C1

```
c1?
```

```
c1!
```

### C2

```
c2?
```

```
c2!
```

### C3 (skip)

```
c3?
```

```
c3!
```
````

```
[
    Test {
        section: "A",
        name: "A1",
        case: "a1?",
        expected: Valid(
            "a1!",
        ),
    },
    Test {
        section: "A",
        name: "A2",
        case: "a2?",
        expected: Valid(
            "a2!",
        ),
        skip: true,
    },
    Test {
        section: "A",
        name: "A3",
        case: "a3?",
        expected: Valid(
            "a3!",
        ),
    },
    Test {
        section: "B",
        name: "B1",
        case: "b1?",
        expected: Valid(
            "b1!",
        ),
        skip: true,
    },
    Test {
        section: "B",
        name: "B2",
        case: "b2?",
        expected: Valid(
            "b2!",
        ),
        skip: true,
    },
    Test {
        section: "B",
        name: "B3",
        case: "b3?",
        expected: Valid(
            "b3!",
        ),
        skip: true,
    },
    Test {
        section: "C",
        name: "C1",
        case: "c1?",
        expected: Valid(
            "c1!",
        ),
    },
    Test {
        section: "C",
        name: "C2",
        case: "c2?",
        expected: Valid(
            "c2!",
        ),
    },
    Test {
        section: "C",
        name: "C3",
        case: "c3?",
        expected: Valid(
            "c3!",
        ),
        skip: true,
    },
]
```

### Lists as expected

````markdown
---
format:
    lists-as-expected: true
---

### A

```
case
```

- expected
````

```
[
    Test {
        name: "A",
        case: "case",
        expected: Valid(
            "- expected",
        ),
    },
]
```

### Transforms

````markdown
---
format:
    transform: basic
---

### A

```
case
```

```
expected
```
````

```
[
    Test {
        name: "A",
        case: "case",
        expected: Valid(
            "expected",
        ),
        transform: Basic,
    },
]
```

### Merge standard error

````markdown
---
merge-stderr: true
---

### A

```
case
```

```
expected
```
````

```
[
    Test {
        name: "A",
        case: "case",
        expected: Valid(
            "expected",
        ),
        merge_stderr: true,
    },
]
```

### Wildcard lines

````markdown
---
format:
    wildcard-lines: true
---

### A

```
case
```

```
expected
```
````

```
[
    Test {
        name: "A",
        case: "case",
        expected: Valid(
            "expected",
        ),
        wildcard_lines: true,
    },
]
```
