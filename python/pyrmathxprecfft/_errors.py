"""Public input and overflow errors."""

class XprecFftError(ValueError):
    """A C or Python input error with kind, name and reason."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        """Store the C error fields and a readable message."""
        self.kind = kind
        self.name = name
        self.reason = reason
        super().__init__(f"{kind}: {name}: {reason}")


class XprecFftOverflowError(XprecFftError, OverflowError):
    """An integer or length that does not fit the C interface."""

