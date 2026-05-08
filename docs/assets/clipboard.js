const copyIcon = document.querySelector('#copy_icon').content;
const failedIcon = document.querySelector('#failed_icon').content;
const successIcon = document.querySelector('#success_icon').content;

let endFeedbackEarly = null;

function copyFeedback(content, feedbackIcon, copyButton) {
    if (endFeedbackEarly) { endFeedbackEarly(); }

    copyButton.replaceChildren(feedbackIcon.cloneNode(true));

    function endFeedback() {
        copyButton.replaceChildren(copyIcon.cloneNode(true));
        endFeedbackEarly = null;
    }

    const endFeedbackScheduled = setTimeout(endFeedback, 3000);

    endFeedbackEarly = () => {
        clearTimeout(endFeedbackScheduled);
        endFeedback();
    };
}

if (navigator.clipboard) {
    for (const code of document.querySelectorAll('pre code')) {
        const button = document.createElement('button');

        button.append(copyIcon.cloneNode(true));

        button.addEventListener('click', () => {
            const content = code.textContent;

            navigator.clipboard
                .writeText(content)
                .then(() => copyFeedback(content, successIcon, button))
                .catch(_err => copyFeedback(content, failedIcon, button));
        });

        code.parentElement.append(button);
    }
}
