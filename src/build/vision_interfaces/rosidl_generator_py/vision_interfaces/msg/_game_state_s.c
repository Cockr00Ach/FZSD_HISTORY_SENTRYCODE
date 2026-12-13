// generated from rosidl_generator_py/resource/_idl_support.c.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice
#define NPY_NO_DEPRECATED_API NPY_1_7_API_VERSION
#include <Python.h>
#include <stdbool.h>
#ifndef _WIN32
# pragma GCC diagnostic push
# pragma GCC diagnostic ignored "-Wunused-function"
#endif
#include "numpy/ndarrayobject.h"
#ifndef _WIN32
# pragma GCC diagnostic pop
#endif
#include "rosidl_runtime_c/visibility_control.h"
#include "vision_interfaces/msg/detail/game_state__struct.h"
#include "vision_interfaces/msg/detail/game_state__functions.h"


ROSIDL_GENERATOR_C_EXPORT
bool vision_interfaces__msg__game_state__convert_from_py(PyObject * _pymsg, void * _ros_message)
{
  // check that the passed message is of the expected Python class
  {
    char full_classname_dest[44];
    {
      char * class_name = NULL;
      char * module_name = NULL;
      {
        PyObject * class_attr = PyObject_GetAttrString(_pymsg, "__class__");
        if (class_attr) {
          PyObject * name_attr = PyObject_GetAttrString(class_attr, "__name__");
          if (name_attr) {
            class_name = (char *)PyUnicode_1BYTE_DATA(name_attr);
            Py_DECREF(name_attr);
          }
          PyObject * module_attr = PyObject_GetAttrString(class_attr, "__module__");
          if (module_attr) {
            module_name = (char *)PyUnicode_1BYTE_DATA(module_attr);
            Py_DECREF(module_attr);
          }
          Py_DECREF(class_attr);
        }
      }
      if (!class_name || !module_name) {
        return false;
      }
      snprintf(full_classname_dest, sizeof(full_classname_dest), "%s.%s", module_name, class_name);
    }
    assert(strncmp("vision_interfaces.msg._game_state.GameState", full_classname_dest, 43) == 0);
  }
  vision_interfaces__msg__GameState * ros_message = _ros_message;
  {  // current_robot_quantity
    PyObject * field = PyObject_GetAttrString(_pymsg, "current_robot_quantity");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->current_robot_quantity = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // blood_warn_state
    PyObject * field = PyObject_GetAttrString(_pymsg, "blood_warn_state");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->blood_warn_state = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // game_process
    PyObject * field = PyObject_GetAttrString(_pymsg, "game_process");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->game_process = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // current_state_left_time
    PyObject * field = PyObject_GetAttrString(_pymsg, "current_state_left_time");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->current_state_left_time = (float)PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // is_success_ourpreempt
    PyObject * field = PyObject_GetAttrString(_pymsg, "is_success_ourpreempt");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->is_success_ourpreempt = (uint8_t)PyLong_AsUnsignedLong(field);
    Py_DECREF(field);
  }
  {  // is_success_enemypreempt
    PyObject * field = PyObject_GetAttrString(_pymsg, "is_success_enemypreempt");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->is_success_enemypreempt = (uint8_t)PyLong_AsUnsignedLong(field);
    Py_DECREF(field);
  }

  return true;
}

ROSIDL_GENERATOR_C_EXPORT
PyObject * vision_interfaces__msg__game_state__convert_to_py(void * raw_ros_message)
{
  /* NOTE(esteve): Call constructor of GameState */
  PyObject * _pymessage = NULL;
  {
    PyObject * pymessage_module = PyImport_ImportModule("vision_interfaces.msg._game_state");
    assert(pymessage_module);
    PyObject * pymessage_class = PyObject_GetAttrString(pymessage_module, "GameState");
    assert(pymessage_class);
    Py_DECREF(pymessage_module);
    _pymessage = PyObject_CallObject(pymessage_class, NULL);
    Py_DECREF(pymessage_class);
    if (!_pymessage) {
      return NULL;
    }
  }
  vision_interfaces__msg__GameState * ros_message = (vision_interfaces__msg__GameState *)raw_ros_message;
  {  // current_robot_quantity
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->current_robot_quantity);
    {
      int rc = PyObject_SetAttrString(_pymessage, "current_robot_quantity", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // blood_warn_state
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->blood_warn_state);
    {
      int rc = PyObject_SetAttrString(_pymessage, "blood_warn_state", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // game_process
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->game_process);
    {
      int rc = PyObject_SetAttrString(_pymessage, "game_process", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // current_state_left_time
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->current_state_left_time);
    {
      int rc = PyObject_SetAttrString(_pymessage, "current_state_left_time", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // is_success_ourpreempt
    PyObject * field = NULL;
    field = PyLong_FromUnsignedLong(ros_message->is_success_ourpreempt);
    {
      int rc = PyObject_SetAttrString(_pymessage, "is_success_ourpreempt", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // is_success_enemypreempt
    PyObject * field = NULL;
    field = PyLong_FromUnsignedLong(ros_message->is_success_enemypreempt);
    {
      int rc = PyObject_SetAttrString(_pymessage, "is_success_enemypreempt", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }

  // ownership of _pymessage is transferred to the caller
  return _pymessage;
}
