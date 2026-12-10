/**
 * @typedef {Object} Submission
 * @property {string} username - The username of the submitter
 * @property {number} q1 - Integer answer to question 1
 */

/**
 * @typedef {Submission[]} Results - Array of submission objects
 */

/**
 * Fetches the results data from the API
 * @async
 * @function getResultsJson
 * @returns {Promise<Results>} Promise resolving to an array of submission objects
 */
async function getResultsJson() {
    let res = await fetch("/api/results");
    let data = await res.json();
    return data;
}

/**
 * Finds a submission by username in the results array
 * @function getSubmissionByUser
 * @param {Results} results - Array of submission objects to search through
 * @param {string} username - The username to find
 * @returns {Submission|undefined} The submission object if found, undefined otherwise
 */
function getSubmissionByUser(results, username) {
    let submission = results.find(sub => sub.username === username);
    return submission;
}