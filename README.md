# questions
a repository to learn more about what makes good tests


## Design decisions
Where should we direct the user after test submission? Two major options:
1. redirect to results page, which only exists to make API requests to the backend about a specific test submission
    - needs:
    - a new page with fetch calls
    - added endpoints to the backend
    - user redirect on submission (probably using Location: header in server response)
2. keep the user on the same page, but update the page content with the test results
    - needs:
    - modifications to test-taking page
        - likely add elements below the submission button that only display after JSON is received
    - possibly same or fewer additions to backend endpoint
        - since we know the user just submitted the form (and doesn't have any data on their results yet), we could just bundle everything into one big JSON object
    - no redirect

## AI usage
- generating JS typedefs
- rewriting readme todos

## Todos:
- add way to display number of correct answers
- calculate test statistics on the backend, send to frontend
    - calculate mean test score except a question, item discrimination, item difficulty, question mean
    - [Item analysis methodology (UW)](https://www.washington.edu/assessment/scanning-scoring/scoring/reports/item-analysis/)
- add AI test-taker
    - come up with typescript harness loop
    - use decision model with `choice`, ask it to select the best answer, pass possible answers as choices
        - [Typesafe AI `choice` primitive docs](https://docs.typesafe.ai/primitives/choice)
    - add answer selection tools that call playwright tests
        - get the choice from model (Jev) as text
            - possibly log confidence level?
        - call playwright function to select html input element with matching innertext