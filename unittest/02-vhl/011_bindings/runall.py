#!/usr/bin/env python3

import os
import subprocess

testgroups = []

utestdir = os.getcwd()

for item in os.listdir():
	itempath = os.path.join(utestdir, item)
	if not os.path.isdir(itempath):
		continue
	elif item == 'dontrun':
		continue

	testgroups.append(itempath)

testgroups.sort()

for testgroup in testgroups:
	groupname = os.path.basename(testgroup)

	print('#================================================================#')
	print(f"# Running TEST GROUP: `{groupname}`")
	print('#================================================================#')

	os.chdir(testgroup)

	vbld_fname = None
	for fname in os.listdir(os.getcwd()):
		if fname.endswith(".vbld"):
			vbld_fname = fname
			break;

	try:
		subprocess.run(['vintagecc', '--run', vbld_fname])
	except:
		pass
	print()
	print()
