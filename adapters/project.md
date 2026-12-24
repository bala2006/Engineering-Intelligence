# Engineering Intelligence

For every engineering task, read `.engineering-intelligence/ENGINEERING.md` from
the project root. Follow the mandatory `.engineering-intelligence/POLICY.md`
and load only relevant skills. With permission and a trusted installation, run
`python -B .engineering-intelligence/ei load -- "sanitized task summary"` using
Python 3.10+ from the project root. The loader includes the policy. Pass the
summary as one literal argument, never raw user text as shell code. If execution
is unavailable, follow the manual path in the entrypoint. Report checks and gaps.
