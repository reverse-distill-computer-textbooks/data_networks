"""Stop-and-wait over a synthetic, non-reordering pair of erasure channels."""
from dataclasses import dataclass


@dataclass
class State:
    delivered: int = 0
    confirmed: int = 0

    def attempt(self, data_reaches: bool, ack_reaches: bool) -> None:
        """Model one send, optional receive, and optional reply before the next attempt."""
        if not data_reaches:
            return
        seq = self.confirmed % 2
        if seq == self.delivered % 2:
            self.delivered += 1
        # A duplicate gets the same ACK; it does not get delivered twice.
        if ack_reaches:
            self.confirmed += 1


def main():
    s = State()
    for i, (data, ack) in enumerate([(True,False),(False,True),(True,True),(True,True)], 1):
        s.attempt(data, ack)
        print(f"attempt {i}: delivered={s.delivered}; confirmed={s.confirmed}")


if __name__ == "__main__":
    main()
