from setuptools import find_packages
from setuptools import setup

setup(
    name='fzsd_rm_interfaces',
    version='1.0.0',
    packages=find_packages(
        include=('fzsd_rm_interfaces', 'fzsd_rm_interfaces.*')),
)
