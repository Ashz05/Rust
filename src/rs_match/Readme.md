## Match

When you have many choices, using `match` is easier than writing lots of `if...else`:

* The `match` variable ( **day** ) is evaluated once.

  * The value of the day variable is compared with the values of each "branch"
  * Each branch starts with a value, followed by `=>` and a result
  * If there is a match, the associated block of code is executed
  * `_` is used to specify some code to run if there is no match (like `default` in other languages).
* In the example above, the value of *day* is  **4** , meaning "Thursday" will be printed
