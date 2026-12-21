#!/usr/bin/env python3
import os
import signal
import subprocess

vll_suffix     = '.vll'
vintage_suffix = '.vnt'
target         = '--target=c64'

utests = []

def get_d64_name(vhl_fname):
	d64_fname = vhl_fname[:-4] + ".d64"
	return d64_fname

def get_vll_name(vhl_fname):
	vll_fname = vhl_fname[:-4] + ".vll"
	return vll_fname

def get_utest_name(vhl_fname):
	utest_fname = vhl_fname[:-4] + ".utest"
	return utest_fname



for entry in os.listdir():
	if entry.endswith(vintage_suffix):
		utests.append(entry)


utests.sort()

for utest in utests:

	print('#----------------------------------------------------------------#')
	print(f"# Running UNIT TEST: `{utest}`")
	print('#----------------------------------------------------------------#')

	d64name = get_d64_name(utest)
	utest_name = get_utest_name(utest)

	if os.path.exists(utest_name):
		os.remove(utest_name)

	subprocess.run(["vintagecc", target, utest])

	utest_vll = get_vll_name(utest)
	subprocess.run(["vintagecc", target, utest_vll])

	assmname = utest_vll.split('.')[0] + '.s'
	subprocess.run([
		'cl65', '-t', 'c64', '-o', 'utest.prg', '-l', f'{assmname}.list', assmname])

	subprocess.run([
		'dtools', 'create', '-f', d64name, '-t', '35'])
	subprocess.run([
		'dtools', 'format', '-f', d64name, '-n', 'UTEST', '-i', '01'])
	subprocess.run([
		'dtools', 'insert', '-f', d64name, '-n', 'UTEST.PRG', '-i', 'utest.prg'])

	p = subprocess.run([
		'vice_c64', 
		'-warp', 
		'-loglimit', '0',
		'-limitcycles', '50000000',
		d64name])

	print(f"extracting text file... `{utest_name}`")
	subprocess.run([
		'dtools', 'extract-text', '-f', d64name, '-n', 'UTEST', '-o', utest_name])

	print()
