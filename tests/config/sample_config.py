# Sample configuration file for find_unicode_control2.py testing

# Exclude patterns (regular expressions for file paths)
scan_exclude = [
    r'\.tmp$',          # Exclude .tmp files
    r'/temp/',          # Exclude temp directories
    r'\.backup$',       # Exclude backup files
]

# MIME type exclusions (regular expressions)
scan_exclude_mime = [
    r'text/x-shellscript$',  # Exclude shell scripts
    r'text/x-makefile$',     # Exclude makefiles
]
