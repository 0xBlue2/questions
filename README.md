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