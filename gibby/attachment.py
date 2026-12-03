"""Host-local lifecycle model, not an authentication or IPC implementation.

The future host authenticates and authorizes a request BEFORE calling offer().
The owner thread serializes all transitions. IDs are unique for each tab lifetime.
"""

from dataclasses import dataclass
from enum import Enum, auto
from secrets import token_hex


class Mode(Enum):
    TERMINAL = auto()
    PENDING = auto()
    NATIVE = auto()


@dataclass(frozen=True)
class Lease:
    tab_id: str
    epoch: int
    nonce: str


class Slot:
    def __init__(self, tab_id: str):
        if not tab_id:
            raise ValueError("tab identity required")
        self.tab_id = tab_id
        self.epoch = 0
        self.mode = Mode.TERMINAL
        self._lease: Lease | None = None

    def offer(self) -> Lease:
        """Called only by the trusted host, never directly from client bytes."""
        if self.mode is not Mode.TERMINAL:
            raise RuntimeError("attachment already pending or active")
        self.epoch += 1
        self._lease = Lease(self.tab_id, self.epoch, token_hex(16))
        self.mode = Mode.PENDING
        return self._lease

    def activate(self, lease: Lease) -> bool:
        if self.mode is not Mode.PENDING or lease != self._lease:
            return False
        self.mode = Mode.NATIVE
        return True

    def accepts_frame(self, lease: Lease) -> bool:
        return self.mode is Mode.NATIVE and lease == self._lease

    def finish(self, lease: Lease) -> bool:
        if self.mode is Mode.TERMINAL or lease != self._lease:
            return False
        self.restore()
        return True

    def restore(self) -> None:
        """Host cancellation, timeout, disconnect or teardown; idempotent."""
        if self.mode is Mode.TERMINAL:
            return
        self._lease = None
        self.epoch += 1
        self.mode = Mode.TERMINAL
