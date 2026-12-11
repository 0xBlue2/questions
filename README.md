# questions
a repository to learn more about what makes good tests

## Screenshots

### Survey Page
![Survey Page](docs/images/survey_page.png)

### Results Page
![Results Page](docs/images/results_page.png)


## Design decisions
Where should we direct the user after test submission? Two major options:
1. (chosen option) - redirect to results page, which only exists to make API requests to the backend about a specific test submission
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
- **Results Display**
  - Add a summary to show the number of correct answers per user/submission.

- **Backend Statistics**
  - Calculate and send quiz statistics to the frontend:
    - Mean score (excluding individual questions)
    - Question discrimination (Pearson correlation, estimates how well this question "fits"/measures the same thing as the rest of the question)
    - Item difficulty (for this simple test, it's the percentage of test-takers who got the question right)
    - Question mean (average score per question - correct answer = 1, incorrect answer = 0)
    - Reference: [Item Analysis Methodology (UW)](https://www.washington.edu/assessment/scanning-scoring/scoring/reports/item-analysis/)

- **AI Test-Taker**
  - Design a TypeScript harness to simulate test-taking.
  - Integrate a decision model (e.g., Typesafe AI's [`choice` primitive](https://docs.typesafe.ai/primitives/choice)):
    - Pass question text and options as `choices` to the model.
    - Log confidence scores (if available).
  - Use Playwright to automate UI interactions:
    - Map model output (e.g., "Paris") to the corresponding `<input>` element and select it.
    - *Requires*: Playwright installed, API access to Typesafe AI.