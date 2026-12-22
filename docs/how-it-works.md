# How Arke Protects

For everyone who uses Arke or explains it to others. The reasons behind it are in [ADR 002](adr/002-formats-and-defaults.md).

## Protecting

Protecting turns a message, a file or a folder into something nobody can read. Only the right password or key file turns it back. You can send the result by email, keep it on a USB stick or put it in a cloud folder. Whoever finds it sees how large it is, and nothing else.

The apps call this locking and unlocking.

Arke works on your device. It needs no account and sends nothing anywhere. The original stays as it is: Arke makes a protected copy and never deletes anything. Open the copy once before you delete the original.

## Password or Key File

| | Password | Key File |
| --- | --- | --- |
| Good for | One message or file, sent to somebody you can talk to | People who send you things often, and your own backups |
| The other person needs | The password. Tell them in another way, such as a phone call, never in the same message | Nothing secret. They use your **lock**, which you can send to anyone |
| The danger | A password that is easy to guess | Losing the file |

A lock and a key file belong together, like a padlock and its key. Give the lock to everyone. They protect things with it, and only your key file opens them. A lock can never open anything.

When somebody sends you their lock, compare the 30 digits that Arke shows for it over the phone. If they are the same, nobody swapped the lock on the way.

## Good Passwords

Let Arke make the password. It is seven ordinary words, easy to read out and to write down, and too many to guess. Arke refuses a password that is easy to guess, because whoever has the file can try passwords for years.

"Faster", "balanced" and "stronger" set how much work each try is. Balanced is right for nearly everything. Choose faster for an old phone. Stronger needs a computer with memory to spare, also for the person who opens it.

## When It Does Not Open

| Arke says | What happened | What to do |
| --- | --- | --- |
| This password does not open it | A typing mistake or another password | Try again. Nothing is lost and there is no limit |
| This key file does not open it | It was protected for another lock | Look for the other key file, or ask the sender to use your lock |
| It was changed or is incomplete | Part of the file is missing or different | Ask for a new copy. Arke does not show a half-opened file |

A failed try never changes the protected file.

## When the Password or Key File Is Lost

**Then the content is lost.** Nobody can open it, and neither can the people who make Arke. There is no reset and no secret way in. If there were one, others could use it too.

So prepare before you need it:

- Write the password on paper and keep it where you keep other important papers.
- Copy the key file to a second place, such as a USB stick in a drawer. Save it with a password if others could find it.
- Make a second key file as a spare, keep it somewhere else, and protect important things with both locks. Then either one opens them.

If somebody else got your password or key file, they can open everything that was protected with it, also old copies. Make a new one, protect your things again and delete the old copies.

## Signing Is Something Else

Signing answers two questions: who made this, and did anybody change it? **It hides nothing.** Everybody can read what you signed.

| | Protecting | Signing |
| --- | --- | --- |
| Hides the content | Yes | No |
| Shows who made it | No | Yes |
| Shows that it was changed | Yes | Yes |
| Shows that somebody replaced all of it | Only with a password they do not know | Yes |

You sign with your signing key and share the public half of it. Others check with the public half. Compare its digits with the signer once, or a stranger could give you their own. To hide something and prove that it is from you, sign it first and protect the content and the signature together, in one folder.

## Without Arke

Arke uses two open formats, so you are not tied to it.

```sh
age -d -o photo.jpg photo.jpg.age            # A file with a password
age -d -i my.key trip.age | tar x            # A folder with a key file
minisign -V -P "$(cat sam.sign.pub)" -m contract.pdf   # A signature
```

Locks and key files need age 1.3 or newer.
