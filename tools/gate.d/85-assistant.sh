# Descriptions of the functions for assistants, their examples and the word search.
step "assistant: entries, examples and questions (the Python step built target/python-package)"
PYTHONPATH=target/python-package python3 tools/check_assistant.py pyrmathxprecfft --self-test
PYTHONPATH=target/python-package python3 tools/check_assistant.py pyrmathxprecfft
