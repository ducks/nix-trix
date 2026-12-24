## Why it is useful

Try this prediction before evaluating the example. Will the outer set succeed if one element inside its list throws? A shallow probe only evaluates enough to see the set. The second probe forces its contents.

## How to use it

Save the expression as example.nix and run nix-instantiate --eval --strict example.nix. Expect shallow = true and deep = false. Use this on small, finite data structures. Forcing an entire package set can be extremely expensive.

## Check your work

Replace the throw expression with 443. Both probes should succeed. tryEval catches explicit throws and failed assertions, but some errors such as type errors still escape.
