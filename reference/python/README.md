# Historical GTK3/VTE behavioral reference

This is the exact initial Python pilot, archived after the owner selected Rust as Gibby's implementation language. It is **not** the application, build, runtime, production dependency or primary CI gate. Do not develop production features here.

Source commit: [7ef1393](https://github.com/femboy2112/gibby/commit/7ef1393dcb6ae2093f8c5197914f0646507a1da8). Historical [CI 47226765089](https://github.com/femboy2112/gibby/actions/runs/47226765089): 13 tests passed and real VTE PTY child exit 23 under Xvfb (GTK 3.24, VTE 0.76).

Only for behavioral comparison when useful:
```sh
cd reference/python
python3 -m unittest discover -s tests -v
# GTK3/VTE GI packages required for this historical fixture only
xvfb-run -a /usr/bin/python3 -m gibby --smoke
```
