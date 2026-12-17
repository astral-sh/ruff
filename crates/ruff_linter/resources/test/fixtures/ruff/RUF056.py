my_dict = {"key": "value", "other_key": "other_value"}

# Removing an argument with inline comments must remain unsafe.
value = not my_dict.get("key", # comment1
                     [] # comment2
                     ) # [RUF056]
