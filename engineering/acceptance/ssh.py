"""Small SSH input normalisers shared by guest acceptance tooling."""


def public_key_material(value: str) -> str:
    """Return the algorithm and base64 key, excluding optional authorized_keys comment."""
    fields = value.strip().split()
    if len(fields) < 2 or not fields[0].startswith(("ssh-", "ecdsa-", "sk-")):
        raise ValueError("expected an SSH public key containing an algorithm and key blob")
    return " ".join(fields[:2])
