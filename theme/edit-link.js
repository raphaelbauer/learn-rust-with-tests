// Adds a feedback line to the end of every page: an "Edit this page on GitHub" link and an email
// address. The link reuses the URL of mdBook's "Suggest an edit" icon (edit-url-template in book.toml).
(function () {
  "use strict";

  function addFeedbackLine() {
    const edit = document.querySelector('a[rel="edit"]');
    const main = document.querySelector("main");
    if (!edit || !main) {
      return;
    }

    const editLink = document.createElement("a");
    editLink.href = edit.href;
    editLink.textContent = "Edit this page on GitHub";

    const mailLink = document.createElement("a");
    mailLink.href = "mailto:r@raphaelbauer.com";
    mailLink.textContent = "r@raphaelbauer.com";

    const line = document.createElement("p");
    line.className = "feedback-line";
    line.append("Found a bug or have feedback? ", editLink, " or write to ", mailLink, ".");

    main.append(document.createElement("hr"), line);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", addFeedbackLine);
  } else {
    addFeedbackLine();
  }
})();
